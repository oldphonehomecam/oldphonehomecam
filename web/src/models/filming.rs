//! How this device does as a camera, and why it can't be one.

use crate::models::failure::Failure;
use protocol::Reason;

/// Where the camera stands with the home computer.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub enum Conn {
    /// not running
    #[default]
    Off,
    /// looking for the home computer
    Looking,
    /// the home computer can't be reached: recording here, trying again
    Away,
    /// the owner hasn't approved this camera yet
    Waiting,
    /// the home computer said no
    Refused(Reason),
    /// in, sending to this home (its name)
    In(String),
}

/// Why the camera stopped by itself.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Why {
    /// the camera went away (unplugged, taken by another app)
    Gone,
    /// no video for 15 s
    NoVideo,
    /// the same camera was started again elsewhere
    Replaced,
    /// the owner removed this camera
    Removed,
    /// the browser's video encoder failed
    Encoder(Failure),
}

/// Why this device's camera can't be opened.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum NoCamera {
    /// the person or the browser said no
    Blocked,
    /// no camera at all
    Missing,
    /// another app holds it
    Busy,
    /// the page isn't on HTTPS, so browsers don't offer the camera
    Insecure,
    Other(Failure),
}
