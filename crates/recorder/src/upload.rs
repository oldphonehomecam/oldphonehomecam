//! The camera's side of the exchange with its home computer, without I/O, so every camera (browser,
//! Android, Linux) follows the same rules. After the home computer's welcome, offer what the outbox holds
//! (40 pieces at a time, at most every 2 s, while nothing is in flight); send what the home computer
//! wants; on its ack, drop each piece, or keep its video when the home keeps videos on the camera;
//! offer again if the home computer goes quiet for a minute. The camera does the I/O for each [`Step`].

use std::collections::HashMap;

use domain::{CameraRetention, CameraSettings, Piece};
use protocol::Msg;

/// A piece waiting in a camera's outbox, as the camera's outbox names it.
pub trait Pending: Clone {
    fn piece(&self) -> &Piece;
}

impl Pending for Piece {
    fn piece(&self) -> &Piece {
        self
    }
}

/// What a message from the home computer asks of the camera.
pub enum Step<P> {
    /// sign this nonce with the camera's key and answer with `Msg::Proof`
    Prove(String),
    /// in: the home's name, the owner's settings for this camera (if any), the codecs its viewers
    /// play
    Welcome {
        home_name: String,
        settings: Option<CameraSettings>,
        codecs: Vec<String>,
    },
    /// send these pieces' frames: `Some`, offered now (read it from the outbox); `None`, a kept
    /// video someone is watching. Call [`Upload::lost`] for one that cannot be read.
    Send(Vec<(String, Option<P>)>),
    /// the home computer has these: drop each, or keep it (`true`, video kept on the camera); then, with
    /// `prune`, trim what is kept to its limits
    Done {
        pieces: Vec<(P, bool)>,
        prune: Option<CameraRetention>,
    },
    /// start or stop live video
    Live(bool),
    /// play what the owner says, at `volume` percent, and answer with `Msg::Said` once it starts
    Say {
        id: u32,
        volume: u8,
        pcm: Vec<i16>,
    },
    /// the certificates of the home's computers: the camera sends to these only
    Home(Vec<String>),
    /// the owner deleted this recording: drop what is waiting or kept of it
    Forget(String),
    /// this camera was started again elsewhere: stop
    Replaced,
    /// the owner removed this camera: stop (a person starting it again asks to join again)
    Removed,
    /// the home computer refused the camera: show `status`, close, and try again after `wait_s`
    Refused {
        status: String,
        approving: bool,
        wait_s: u64,
    },
    Nothing,
}

/// One connection's state. Times are seconds on any steady clock.
pub struct Upload<P> {
    /// offered and not yet acknowledged, by hash
    inflight: HashMap<String, P>,
    last_offer: Option<f64>,
    /// the home computer's last sign of taking pieces
    last_progress: f64,
    welcomed: bool,
    /// keep sent videos for the home (the home computer says so on each connect)
    retention: Option<CameraRetention>,
}

impl<P: Pending> Upload<P> {
    pub fn new(now: f64) -> Self {
        Self { inflight: HashMap::new(), last_offer: None, last_progress: now, welcomed: false, retention: None }
    }

    pub const fn welcomed(&self) -> bool {
        self.welcomed
    }

    /// Is it time to offer more? Then read the outbox's ready pieces and call [`Self::offer`].
    /// Also starts over when the home computer went quiet with pieces in flight.
    pub fn due(&mut self, now: f64) -> bool {
        let due = self.welcomed && self.inflight.is_empty() && self.last_offer.is_none_or(|t| now - t > 2.0);
        if due {
            self.last_offer = Some(now);
        }
        if !self.inflight.is_empty() && now - self.last_progress > 60.0 {
            self.inflight.clear(); // the home computer went quiet: offer again
        }
        due
    }

    /// The offer of the first 40 ready pieces, if there are any.
    pub fn offer(&mut self, ready: Vec<P>, now: f64) -> Option<Msg> {
        let batch: Vec<P> = ready.into_iter().take(40).collect();
        if batch.is_empty() {
            return None;
        }
        let pieces = batch.iter().map(|p| p.piece().clone()).collect();
        self.inflight = batch.into_iter().map(|p| (p.piece().hash.clone(), p)).collect();
        self.last_progress = now;
        Some(Msg::Have { pieces })
    }

    /// A wanted piece could not be read: it is no longer in flight.
    pub fn lost(&mut self, hash: &str) {
        self.inflight.remove(hash);
    }

    pub fn on_message(&mut self, m: Msg, now: f64) -> Step<P> {
        match m {
            Msg::Challenge { nonce } => Step::Prove(nonce),
            Msg::Welcome { home_name, settings, codecs, .. } => {
                self.welcomed = true;
                Step::Welcome { home_name, settings, codecs }
            }
            Msg::Want { hashes } => {
                self.last_progress = now;
                Step::Send(hashes.into_iter().map(|h| (h.clone(), self.inflight.get(&h).cloned())).collect())
            }
            Msg::Ack { hashes } => {
                self.last_progress = now;
                let pieces = hashes
                    .iter()
                    .filter_map(|h| self.inflight.remove(h))
                    .map(|p| {
                        let keep = self.retention.is_some() && p.piece().kind.is_video();
                        (p, keep)
                    })
                    .collect();
                Step::Done { pieces, prune: self.retention }
            }
            Msg::CameraRetention { retention } => {
                self.retention = retention;
                Step::Nothing
            }
            Msg::Home { certificates } => Step::Home(certificates),
            Msg::Watch { on, .. } => Step::Live(on),
            Msg::Say { id, sound, volume } => protocol::voice::decode(&sound).map_or(Step::Nothing, |pcm| Step::Say { id, volume, pcm }),
            Msg::Forget { recording, .. } => {
                self.inflight.retain(|_, p| p.piece().recording.as_deref() != Some(recording.as_str()));
                Step::Forget(recording)
            }
            Msg::Replaced => Step::Replaced,
            Msg::Error { message } if message.contains("removed this camera") => Step::Removed,
            Msg::Error { message } if message.contains("approve") => Step::Refused { status: "waiting for the owner to approve this camera (on the watch page)".into(), approving: true, wait_s: 5 },
            Msg::Error { message } => Step::Refused { status: format!("the home computer refused: {message}"), approving: false, wait_s: 20 },
            _ => Step::Nothing,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use domain::Kind;

    fn piece(hash: &str, kind: Kind, recording: Option<&str>) -> Piece {
        Piece { hash: hash.into(), home_id: "home".into(), camera: "c".into(), kind, t0: 0, t1: 0, recording: recording.map(Into::into), seq: 0, size: 1, held: false }
    }

    fn welcome() -> Msg {
        Msg::Welcome { home_id: "home".into(), home_name: "Home".into(), tz: String::new(), owner: false, settings: None, codecs: vec![], hour12: false }
    }

    #[test]
    fn offers_after_welcome_then_waits_for_the_ack() {
        let mut u = Upload::<Piece>::new(0.0);
        assert!(!u.due(0.0), "nothing before the welcome");
        u.on_message(welcome(), 0.0);
        assert!(u.due(1.0));
        let ready: Vec<Piece> = (0..50).map(|i| piece(&format!("h{i}"), Kind::Still, None)).collect();
        let Some(Msg::Have { pieces }) = u.offer(ready, 1.0) else { panic!("an offer") };
        assert_eq!(pieces.len(), 40);
        assert!(!u.due(5.0), "not while pieces are in flight");
        let Step::Done { pieces, prune } = u.on_message(Msg::Ack { hashes: pieces.iter().map(|p| p.hash.clone()).collect() }, 6.0) else { panic!("done") };
        assert_eq!(pieces.len(), 40);
        assert!(pieces.iter().all(|(_, keep)| !keep) && prune.is_none());
        assert!(u.due(6.5), "all acknowledged: the next offer");
        assert!(u.offer(vec![], 6.5).is_none(), "nothing left");
        assert!(!u.due(7.0), "the outbox is looked at every 2 s");
        assert!(u.due(8.6));
    }

    #[test]
    fn keeps_video_when_the_home_holds_videos_on_the_camera() {
        let mut u = Upload::<Piece>::new(0.0);
        u.on_message(welcome(), 0.0);
        u.on_message(Msg::CameraRetention { retention: Some(CameraRetention { gb: 2, days: 7 }) }, 0.0);
        assert!(u.due(1.0));
        u.offer(vec![piece("v", Kind::Chunk, Some("p1")), piece("s", Kind::Still, None)], 1.0);
        let Step::Done { pieces, prune } = u.on_message(Msg::Ack { hashes: vec!["v".into(), "s".into()] }, 2.0) else { panic!("done") };
        let keep: HashMap<String, bool> = pieces.into_iter().map(|(p, k)| (p.hash, k)).collect();
        assert_eq!((keep["v"], keep["s"]), (true, false));
        assert!(prune.is_some());
    }

    #[test]
    fn wanted_lost_forgotten_and_quiet() {
        let mut u = Upload::<Piece>::new(0.0);
        u.on_message(welcome(), 0.0);
        assert!(u.due(1.0));
        u.offer(vec![piece("a", Kind::Chunk, Some("p1")), piece("b", Kind::Chunk, Some("p2"))], 1.0);
        let Step::Send(want) = u.on_message(Msg::Want { hashes: vec!["a".into(), "kept".into()] }, 2.0) else { panic!("send") };
        assert!(want[0].1.is_some() && want[1].1.is_none(), "offered, then a kept video");
        u.lost("a");
        let Step::Forget(p) = u.on_message(Msg::Forget { camera: "c".into(), recording: "p2".into() }, 3.0) else { panic!("forget") };
        assert_eq!(p, "p2");
        assert!(u.due(5.0), "both gone: offer again");
        u.offer(vec![piece("c", Kind::Still, None)], 5.0);
        assert!(!u.due(60.0));
        assert!(!u.due(66.0), "the quiet home computer is noticed first");
        assert!(u.due(70.0), "then offered again");
    }

    #[test]
    fn refusals() {
        let mut u = Upload::<Piece>::new(0.0);
        let Step::Refused { approving, wait_s, .. } = u.on_message(Msg::Error { message: "waiting for the owner to approve this camera".into() }, 0.0) else { panic!() };
        assert!(approving && wait_s == 5);
        let Step::Refused { approving, wait_s, status } = u.on_message(Msg::Error { message: "cameras must be on the home network".into() }, 0.0) else { panic!() };
        assert!(!approving && wait_s == 20 && status.contains("home network"));
        assert!(matches!(u.on_message(Msg::Error { message: "the owner removed this camera".into() }, 0.0), Step::Removed));
    }
}
