//! The native camera's link to the home computer: a WebSocket to the home computer's `/ws/view`, hello and
//! the key's proof, then the exchange every camera follows ([`crate::upload`]): offering what the
//! outbox holds, live video on request, settings from the owner. It reconnects until the camera
//! stops.

use std::io::ErrorKind;
use std::sync::atomic::Ordering;
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;
use std::time::{Duration, Instant};

use domain::{Piece, Power};
use protocol::Msg;
use tungstenite::{Message, WebSocket};

use crate::actions::link::hello::hello;
use crate::actions::shared::Shared;
use crate::adapters::device::LiveTx;
use crate::adapters::files::known_home::Known;
use crate::adapters::socket::reach::reach;
use crate::adapters::socket::stream::Stream;
use crate::services::upload::Upload;

/// One connection, and what is under way on it.
pub(super) struct Connection<'a> {
    pub(super) sh: &'a Arc<Shared>,
    pub(super) home_id: String,
    /// what to remember of the home once it lets this camera in
    pub(super) news: Option<Known>,
    pub(super) encrypted: bool,
    pub(super) t0: Instant,
    sent_power: Option<Power>,
    pub(super) up: Upload<Piece>,
    pub(super) live: LiveTx,
    live_rx: Receiver<Vec<u8>>,
    pub(super) ws: WebSocket<Stream>,
}

pub(super) fn send(ws: &mut WebSocket<Stream>, m: &Msg) -> Result<(), String> {
    ws.send(Message::Text(m.to_json().into())).map_err(|e| e.to_string())
}

/// One connection: Ok(seconds to wait before the next).
pub(super) fn connection(sh: &Arc<Shared>, computer: &str) -> Result<u64, String> {
    let (camera, home_id) = {
        let r = sh.rec();
        (r.camera.clone(), r.home_id.clone())
    };
    let (e, stream, news) = reach(&sh.dir, computer, &home_id)?;
    let encrypted = e.tls.is_some();
    let (mut ws, _) = tungstenite::client(e.url(&e.path).as_str(), stream).map_err(|e| e.to_string())?;
    ws.get_ref()
        .tcp()
        .set_read_timeout(Some(Duration::from_millis(100)))
        .ok();
    hello(sh, &mut ws, camera, &home_id)?;
    let (live_tx, live_rx) = channel::<Vec<u8>>();
    let live = LiveTx {
        tx: live_tx,
        queued: Arc::default(),
    };
    let t0 = Instant::now();
    let up = Upload::<Piece>::new(t0.elapsed().as_secs_f64());
    let mut c = Connection {
        sh,
        home_id,
        news,
        encrypted,
        t0,
        sent_power: None,
        up,
        live,
        live_rx,
        ws,
    };
    loop {
        if sh.stop.load(Ordering::Relaxed) {
            let _ = c.ws.close(None);
            return Ok(0);
        }
        c.send_waiting()?;
        let m = match c.ws.read() {
            Ok(Message::Text(t)) => match Msg::from_json(&t) {
                Ok(m) => m,
                Err(_) => continue,
            },
            Ok(Message::Close(_)) => return Ok(2),
            Ok(_) => continue,
            Err(tungstenite::Error::Io(e)) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
                continue
            }
            Err(e) => return Err(e.to_string()),
        };
        if let Some(wait_s) = c.take(m)? {
            return Ok(wait_s);
        }
    }
}

impl Connection<'_> {
    fn now(&self) -> f64 {
        self.t0.elapsed().as_secs_f64()
    }

    /// Live video, answers, the battery, and what the outbox holds.
    fn send_waiting(&mut self) -> Result<(), String> {
        // live frames first: someone is watching now
        while let Ok(f) = self.live_rx.try_recv() {
            self.live.queued.fetch_sub(f.len(), Ordering::Relaxed);
            self.ws.send(Message::Binary(f.into())).map_err(|e| e.to_string())?;
        }
        for said in self.sh.voice.answers() {
            send(&mut self.ws, &said)?;
        }
        if self.up.welcomed() {
            let p = self.sh.rec().power;
            if self.sent_power != Some(p) {
                send(&mut self.ws, &Msg::Power(p))?;
                self.sent_power = Some(p);
            }
        }
        if self.up.due(self.now()) {
            if let Some(have) = self.up.offer(self.sh.outbox_ready(), self.now()) {
                send(&mut self.ws, &have)?;
            }
        }
        Ok(())
    }
}
