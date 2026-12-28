//! A viewer's connection with a store (the home computer over WebRTC, or the server): requests matched to
//! replies, pieces reassembled and checked, live frames handed to whoever watches.

use crate::adapters::link::{In, Incoming, Link};
use crate::adapters::storage;
use crate::adapters::store::playable::playable;
use crate::models::failure::Failure;
use crate::models::res::Res;
use futures::channel::oneshot;
use protocol::{Assembler, Bin, Msg, Query, Role};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

pub(crate) type LiveFn = Box<dyn FnMut(&Bin, &[u8])>;

pub struct Client {
    pub(crate) link: Link,
    pub(crate) next: Cell<u32>,
    pub(crate) replies: RefCell<HashMap<u32, oneshot::Sender<Msg>>>,
    pub(crate) pieces: RefCell<HashMap<String, Vec<oneshot::Sender<Vec<u8>>>>>,
    pub(crate) asm: RefCell<Assembler>,
    pub(crate) live: RefCell<HashMap<String, LiveFn>>,
    pub closed: Cell<bool>,
    /// the homes, asked together with the hello
    pub(crate) early: RefCell<Option<oneshot::Receiver<Msg>>>,
    /// what the store said in its Welcome
    pub welcome: RefCell<Option<Msg>>,
}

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
            camera: Some(storage::device_id()),
            name: None,
            codecs: playable(),
            key: None,
            fresh: false,
            talks: false,
        })?;
        // everyone who watches wants the homes: no need to wait for the Welcome to ask
        *c.early.borrow_mut() = Some(c.ask(|id| Msg::Query {
            id,
            query: Query::Homes,
        })?);
        // the first message is the Welcome (or an error)
        match inc.recv().await {
            In::Text(m @ Msg::Welcome { .. }) => *c.welcome.borrow_mut() = Some(m),
            In::Text(Msg::Error { reason }) => return Err(Failure::Refused(reason)),
            _ => return Err(Failure::Unreachable),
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
}
