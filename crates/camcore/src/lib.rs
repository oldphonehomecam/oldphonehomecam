//! camcore: the recording core of every homecam camera. It records exactly the same way on
//! every device: periods with movement at full quality with pre-roll, a picture of each
//! period's peak, stills between periods, live video on request (see [`rec`]).
//!
//! The device supplies frames, an encoder and storage. With the `native` feature (Android,
//! Linux) camcore also keeps the outbox in files, holds the camera's key and runs the link to
//! the home's agent ([`Camera`]); the browser builds without it and does those itself. Both
//! follow the same exchange with the agent ([`uplink`]).

pub mod rec;
pub mod uplink;

pub use rec::{effective, Out, Rec, Want};

#[cfg(feature = "native")]
mod key;
#[cfg(feature = "native")]
mod link;
#[cfg(feature = "native")]
mod native;
#[cfg(feature = "native")]
mod outbox;
#[cfg(feature = "native")]
mod trust;
#[cfg(feature = "native")]
mod voice;

#[cfg(feature = "native")]
pub use key::DeviceKey;
#[cfg(feature = "native")]
pub use link::{computers, discover, Found};
#[cfg(feature = "native")]
pub(crate) use native::Shared;
#[cfg(feature = "native")]
pub use native::{camera_id, Camera};
#[cfg(feature = "native")]
pub use trust::Pinned;
#[cfg(feature = "native")]
pub use voice::Voice;

#[cfg(all(feature = "native", target_os = "android"))]
mod android;
