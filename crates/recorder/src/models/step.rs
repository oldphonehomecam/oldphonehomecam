//! What the home computer asks of a camera.

use domain::{CameraRetention, CameraSettings, Piece};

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
    /// video someone is watching. Call [`Upload::lost`](crate::Upload::lost) for one that cannot be read.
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
