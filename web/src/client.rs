//! A viewer's session with a store (the agent over WebRTC, or the server): requests matched to
//! replies, pieces reassembled and checked, live frames handed to whoever watches. Or with a
//! home folder this browser reads itself (no agent): the same queries, answered from the files.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use futures::channel::oneshot;
use proto::{Action, Assembler, Bin, Msg, Query, Role};
use serde::de::DeserializeOwned;

use crate::net::{In, Incoming, Link};
use crate::util::{self, Res};

type LiveFn = Box<dyn FnMut(&Bin, &[u8])>;

pub struct Client {
    link: Option<Link>,
    folder: Option<crate::folder::Reader>,
    next: Cell<u32>,
    replies: RefCell<HashMap<u32, oneshot::Sender<Msg>>>,
    pieces: RefCell<HashMap<String, Vec<oneshot::Sender<Vec<u8>>>>>,
    asm: RefCell<Assembler>,
    live: RefCell<HashMap<String, LiveFn>>,
    pub closed: Cell<bool>,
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
        .filter(|(_, c)| check.call1(&ms, &format!("video/mp4; codecs=\"{c}\"").into()).map(|v| v.is_truthy()).unwrap_or(false))
        .map(|(f, _)| f.to_string())
        .collect()
}

use wasm_bindgen::JsCast;

impl Client {
    /// Say hello on a new link and start routing what comes back.
    pub async fn start(link: Link, mut inc: Incoming, site: &str) -> Res<Rc<Client>> {
        let c = Rc::new(Client {
            link: Some(link),
            folder: None,
            next: Cell::new(1),
            replies: RefCell::default(),
            pieces: RefCell::default(),
            asm: RefCell::default(),
            live: RefCell::default(),
            closed: Cell::new(false),
            welcome: RefCell::default(),
        });
        c.send(&Msg::Hello { role: Role::Viewer, version: 1, site: site.into(), camera: Some(util::device_id()), name: None, codecs: playable(), key: None })?;
        // the first message is the Welcome (or an error)
        match inc.recv().await {
            In::Text(m @ Msg::Welcome { .. }) => *c.welcome.borrow_mut() = Some(m),
            In::Text(Msg::Error { message }) => return Err(message),
            _ => return Err("the store did not answer".into()),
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

    /// A session with a home folder: everything this page may do there (watch, delete).
    pub fn folder(reader: crate::folder::Reader) -> Rc<Client> {
        let (site, site_name) = (reader.folder.site.clone(), reader.folder.name.clone());
        Rc::new(Client {
            link: None,
            folder: Some(reader),
            next: Cell::new(1),
            replies: RefCell::default(),
            pieces: RefCell::default(),
            asm: RefCell::default(),
            live: RefCell::default(),
            closed: Cell::new(false),
            welcome: RefCell::new(Some(Msg::Welcome { site, site_name, tz: String::new(), owner: true, settings: None, codecs: vec![] })),
        })
    }

    pub fn is_folder(&self) -> bool {
        self.folder.is_some()
    }

    fn send(&self, m: &Msg) -> Res<()> {
        self.link.as_ref().map_or(Ok(()), |l| l.send(m))
    }

    fn binary(&self, b: &[u8]) {
        let Some((h, payload)) = proto::decode_bin(b) else { return };
        if let Some(rest) = h.id.strip_prefix("live/") {
            if let Some(f) = self.live.borrow_mut().get_mut(rest) {
                f(&h, payload);
            }
            return;
        }
        let done = self.asm.borrow_mut().push(&h, payload);
        if let Ok(Some((hash, bytes))) = done {
            if proto::hash(&bytes) != hash {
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

    async fn request(&self, m: impl FnOnce(u32) -> Msg) -> Res<serde_json::Value> {
        if self.closed.get() {
            return Err("disconnected".into());
        }
        let id = self.id();
        if let Some(f) = &self.folder {
            return match m(id) {
                Msg::Query { query, .. } => f.query(query).await,
                Msg::Do { action: Action::DeletePeriod { camera, period, .. }, .. } => f.delete_period(&camera, &period).await.map(|_| serde_json::Value::Null),
                _ => Err("this needs the home's agent".into()),
            };
        }
        let (tx, rx) = oneshot::channel();
        self.replies.borrow_mut().insert(id, tx);
        self.send(&m(id))?;
        match rx.await {
            Ok(Msg::Reply { ok: true, data, .. }) => Ok(data),
            Ok(Msg::Reply { error, .. }) => Err(error.unwrap_or("refused".into())),
            _ => Err("disconnected".into()),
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

    /// The site this session's agent serves (empty through the server).
    pub fn site(&self) -> String {
        match &*self.welcome.borrow() {
            Some(Msg::Welcome { site, .. }) => site.clone(),
            _ => String::new(),
        }
    }

    /// A piece's bytes, checked against its hash.
    pub async fn fetch(&self, hash: &str) -> Res<Vec<u8>> {
        if let Some(f) = &self.folder {
            return f.fetch(hash).await;
        }
        let (tx, rx) = oneshot::channel();
        self.pieces.borrow_mut().entry(hash.to_string()).or_default().push(tx);
        if let Err(e) = self.request(|id| Msg::Query { id, query: Query::Fetch { hash: hash.into() } }).await {
            self.pieces.borrow_mut().remove(hash);
            return Err(e);
        }
        // the frames come before the reply; allow a moment for a slow assembly
        match futures::future::select(rx, Box::pin(util::sleep(30_000))).await {
            futures::future::Either::Left((Ok(b), _)) => Ok(b),
            _ => Err("the piece did not arrive".into()),
        }
    }

    /// Watch a camera live: `on_frame` gets every live frame (header, payload).
    pub fn watch(&self, site: &str, camera: &str, on_frame: Option<LiveFn>) {
        let key = format!("{site}/{camera}");
        let on = on_frame.is_some();
        match on_frame {
            Some(f) => self.live.borrow_mut().insert(key, f),
            None => self.live.borrow_mut().remove(&key),
        };
        let _ = self.send(&Msg::Watch { site: site.into(), camera: camera.into(), on });
    }

    /// Talking to the home's agent (which names its site), not the server.
    pub fn is_lan(&self) -> bool {
        !self.site().is_empty()
    }
}
