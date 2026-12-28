//! A running camera in a few facts, for its screen and its encoder.

use domain::{Orientation, Power};
use serde::Serialize;

use crate::models::link_state::{LinkState, Stopped};

/// The Android app gets it as JSON (`Native.status`).
#[derive(Serialize, Clone, Debug)]
pub struct Status {
    pub camera: String,
    pub link: LinkState,
    /// what it sends its home is encrypted (or never leaves this machine)
    pub encrypted: bool,
    pub recording: bool,
    /// someone watches
    pub live: bool,
    pub recordings: u32,
    /// "1280×720", once the encoder said
    pub video: String,
    /// waiting to be sent: pieces, bytes
    pub outbox: (usize, u64),
    /// what the encoder should make: height, frames a second
    pub encode: (u32, u32),
    pub power: Power,
    /// once it stopped by itself
    pub failed: Option<Stopped>,
    /// how the owner says it stands; none: as the device's sensor says
    pub orientation: Option<Orientation>,
}
