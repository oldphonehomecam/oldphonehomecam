//! A viewer's connection with a store (the home computer over WebRTC, or the server): requests matched to
//! replies, pieces reassembled and checked, live frames handed to whoever watches.

use crate::locales::w;

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use domain::HomeInfo;
use futures::channel::oneshot;
use protocol::{Action, Assembler, Bin, Msg, Query, Role};
use serde::de::DeserializeOwned;

use crate::net::{In, Incoming, Link};
use crate::util::{self, Res};

type LiveFn = Box<dyn FnMut(&Bin, &[u8])>;

pub struct Client {
    link: Link,
    next: Cell<u32>,
    replies: RefCell<HashMap<u32, oneshot::Sender<Msg>>>,
    pieces: RefCell<HashMap<String, Vec<oneshot::Sender<Vec<u8>>>>>,
    asm: RefCell<Assembler>,
    live: RefCell<HashMap<String, LiveFn>>,
    pub closed: Cell<bool>,
    /// the homes, asked together with the hello
    early: RefCell<Option<oneshot::Receiver<Msg>>>,
    /// what the store said in its Welcome
    pub welcome: RefCell<Option<Msg>>,
}

/// Codec families this browser can play (MSE).
pub fn playable() -> Vec<String> {
    let w = util::window();
    let ms = ["ManagedMediaSource", "MediaSource"].iter().map(|n| util::get(&w, n)).find(|c| !c.is_undefined());
    let Some(ms) = ms else { return vec![] };
    let check = js_sys::Reflect::get(&ms, &"isTypeSupported".into()).ok().and_then(|f| f.dyn_into::<js_sys::Function>().ok());
    let Some(check) = check else { return vec![] };
    [("avc1", "avc1.640028"), ("vp09", "vp09.00.40.08"), ("av01", "av01.0.08M.08")]
        .iter()
        .filter(|(_, c)| check.call1(&ms, &format!("video/mp4; codecs=\"{c}\"").into()).is_ok_and(|v| v.is_truthy()))
        .map(|(f, _)| f.to_string())
        .collect()
}

use wasm_bindgen::JsCast;

impl Client {
    /// Say hello on a new link and start routing what comes back.
    pub async fn start(link: Link, mut inc: Incoming, home_id: &str) -> Res<Rc<Self>> {
        let c = Rc::new(Self {
            link,
            next: Cell::new(1),
            replies: RefCell::default(),
            pieces: RefCell::default(),
            asm: RefCell::default(),
            live: RefCell::default(),
            closed: Cell::new(false),
            early: RefCell::default(),
            welcome: RefCell::default(),
        });
        c.link.send(&Msg::Hello {
            role: Role::Viewer,
            version: protocol::VERSION,
            home_id: home_id.into(),
            camera: Some(util::device_id()),
            name: None,
            codecs: playable(),
            key: None,
            fresh: false,
            talks: false,
        })?;
        // everyone who watches wants the homes: no need to wait for the Welcome to ask
        *c.early.borrow_mut() = Some(c.ask(|id| Msg::Query { id, query: Query::Homes })?);
        // the first message is the Welcome (or an error)
        match inc.recv().await {
            In::Text(m @ Msg::Welcome { .. }) => *c.welcome.borrow_mut() = Some(m),
            In::Text(Msg::Error { message }) => return Err(message),
            _ => return Err(w().errors.client_the_store_did_not_answer.into()),
        }
        let me = c.clone();
        wasm_bindgen_futures::spawn_local(async move {
            loop {
                match inc.recv().await {
                    In::Text(Msg::Reply { id, ok, error, data }) => {
                        if let Some(tx) = me.replies.borrow_mut().remove(&id) {
                            let _ = tx.send(Msg::Reply { id, ok, error, data });
                        }
                    }
                    In::Text(_) => {}
                    In::Bin(b) => me.binary(&b),
                    In::Closed => break,
                }
            }
            me.closed.set(true);
            me.replies.borrow_mut().clear();
            me.pieces.borrow_mut().clear();
        });
        Ok(c)
    }

    fn binary(&self, b: &[u8]) {
        let Some((h, payload)) = protocol::decode_bin(b) else { return };
        if let Some(rest) = h.id.strip_prefix("live/") {
            if let Some(f) = self.live.borrow_mut().get_mut(rest) {
                f(&h, payload);
            }
            return;
        }
        let done = self.asm.borrow_mut().push(&h, payload);
        if let Ok(Some((hash, bytes))) = done {
            if domain::hash(&bytes) != hash {
                return; // damaged: the waiter times out
            }
            for tx in self.pieces.borrow_mut().remove(&hash).unwrap_or_default() {
                let _ = tx.send(bytes.clone());
            }
        }
    }

    fn id(&self) -> u32 {
        let id = self.next.get();
        self.next.set(id + 1);
        id
    }

    /// Send a request; its reply comes on what this returns.
    fn ask(&self, m: impl FnOnce(u32) -> Msg) -> Res<oneshot::Receiver<Msg>> {
        if self.closed.get() {
            return Err("disconnected".into());
        }
        let id = self.id();
        let (tx, rx) = oneshot::channel();
        self.replies.borrow_mut().insert(id, tx);
        self.link.send(&m(id))?;
        Ok(rx)
    }

    async fn answer(rx: oneshot::Receiver<Msg>) -> Res<serde_json::Value> {
        match rx.await {
            Ok(Msg::Reply { ok: true, data, .. }) => Ok(data),
            Ok(Msg::Reply { error, .. }) => Err(error.unwrap_or_else(|| w().errors.client_refused.into())),
            _ => Err("disconnected".into()),
        }
    }

    async fn request(&self, m: impl FnOnce(u32) -> Msg) -> Res<serde_json::Value> {
        Self::answer(self.ask(m)?).await
    }

    /// The homes and their cameras.
    pub async fn homes(&self) -> Res<Vec<HomeInfo>> {
        let early = self.early.borrow_mut().take();
        match early {
            Some(rx) => serde_json::from_value(Self::answer(rx).await?).map_err(|e| e.to_string()),
            None => self.query(Query::Homes).await,
        }
    }

    pub async fn query<T: DeserializeOwned>(&self, q: Query) -> Res<T> {
        let v = self.request(|id| Msg::Query { id, query: q }).await?;
        serde_json::from_value(v).map_err(|e| e.to_string())
    }

    pub async fn act(&self, action: Action) -> Res<()> {
        self.act_for(action).await.map(|_| ())
    }

    /// An owner action and what it replied with.
    pub async fn act_for(&self, action: Action) -> Res<serde_json::Value> {
        self.request(|id| Msg::Do { id, action }).await
    }

    /// About Wi-Fi cameras, at home.
    pub async fn wifi<T: DeserializeOwned>(&self, what: protocol::WifiAct) -> Res<T> {
        serde_json::from_value(self.request(|id| Msg::Wifi { id, what }).await?).map_err(|e| e.to_string())
    }

    /// The home this connection's home computer serves (empty through the server).
    pub fn home_id(&self) -> String {
        match &*self.welcome.borrow() {
            Some(Msg::Welcome { home_id, .. }) => home_id.clone(),
            _ => String::new(),
        }
    }

    /// A piece's bytes, checked against its hash.
    pub async fn fetch(&self, hash: &str) -> Result<Vec<u8>, FetchError> {
        let (tx, rx) = oneshot::channel();
        self.pieces.borrow_mut().entry(hash.to_string()).or_default().push(tx);
        if let Err(e) = self.request(|id| Msg::Query { id, query: Query::Fetch { hash: hash.into() } }).await {
            self.pieces.borrow_mut().remove(hash);
            return Err(FetchError::Reply(e));
        }
        // the frames come before the reply; allow a moment for a slow assembly
        match futures::future::select(rx, Box::pin(util::sleep(30_000))).await {
            futures::future::Either::Left((Ok(b), _)) => Ok(b),
            _ => Err(FetchError::MissingPiece),
        }
    }

    /// Watch a camera live: `on_frame` gets every live frame (header, payload).
    pub fn watch(&self, home_id: &str, camera: &str, on_frame: Option<LiveFn>) {
        let key = format!("{home_id}/{camera}");
        let on = on_frame.is_some();
        match on_frame {
            Some(f) => self.live.borrow_mut().insert(key, f),
            None => self.live.borrow_mut().remove(&key),
        };
        let _ = self.link.send(&Msg::Watch { home_id: home_id.into(), camera: camera.into(), on });
    }

    /// End the connection: its link closes, and with it the routing of what comes back.
    pub fn close(&self) {
        self.link.close();
    }

    /// Talking to the home computer (which names its home), not the server.
    pub fn is_lan(&self) -> bool {
        !self.home_id().is_empty()
    }
}

pub enum FetchError {
    Reply(String),
    MissingPiece,
}

impl From<FetchError> for String {
    fn from(error: FetchError) -> Self {
        match error {
            FetchError::Reply(detail) => detail,
            FetchError::MissingPiece => w().errors.client_the_piece_did_not_arrive.into(),
        }
    }
}
