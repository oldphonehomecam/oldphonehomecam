//! The homecam wire format, shared by browser cameras and viewers (wasm), the home computer and the
//! server (native).
//!
//! Everything that moves is a **piece**: an MP4 init segment, a 2-second chunk of a video, a
//! picture, a between-recording still, or a recording record (JSON). Pieces are named by the SHA-256
//! of their bytes, so sending one twice is harmless and every hop can ask "which do you lack?".
//!
//! Control messages are JSON text frames ([`Msg`]). Piece bytes and live video travel in binary
//! frames ([`encode_bin`]) small enough for a WebRTC data channel.

pub mod models;

pub use models::{
    answers, cameras::*, computer, frame::*, message::*, password::*, reason::*, request::*, role::*, say::*,
    version::*, voice,
};
