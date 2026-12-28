//! recorder: the recording core of every homecam camera. It records exactly the same way on
//! every device: recordings with movement at full quality with pre-roll, a picture of each
//! recording's peak, stills between recordings, live video on request (see [`Rec`]).
//!
//! The device supplies frames, an encoder and storage. With the `native` feature (Android,
//! Linux) recorder also keeps the outbox in files, holds the camera's key and runs the link to
//! the home computer ([`Camera`]); the browser builds without it and does those itself. Both
//! follow the same exchange with the home computer ([`Upload`]).

#[cfg(feature = "native")]
pub mod actions;
#[cfg(feature = "native")]
pub mod adapters;
pub mod models;
pub mod services;

#[cfg(feature = "native")]
pub use actions::camera::{camera_id, Camera};
#[cfg(feature = "native")]
pub use adapters::{
    files::key::DeviceKey,
    http::discover::{computers, discover, Found},
    socket::pinned::Pinned,
};
#[cfg(feature = "native")]
pub use models::voice::Voice;
pub use models::{
    out::{Out, Want},
    step::{Pending, Step},
};
pub use services::{
    avcc::avcc, recording::close::recording_of, recording::state::Rec, saving_power::effective, shrink::shrink,
    upload::Upload,
};

// the paths from before; gone once everyone uses the flat ones
pub mod upload {
    pub use crate::{Pending, Step, Upload};
}
