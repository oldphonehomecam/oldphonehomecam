//! What the camera page shows of the recording.

use crate::models::failure::Failure;
use crate::models::filming::{Conn, Why};
use domain::{Between, CameraSettings, Power};
use leptos::prelude::*;

/// What the page shows.
#[derive(Clone, Copy)]
pub struct Status {
    pub conn: RwSignal<Conn>,
    /// the outbox can't be written: why
    pub storage: RwSignal<Option<Failure>>,
    /// pieces waiting, bytes
    pub outbox: RwSignal<(usize, u64)>,
    pub is_recording: RwSignal<bool>,
    pub live: RwSignal<bool>,
    pub video: RwSignal<String>,
    pub recordings: RwSignal<u32>,
    /// the camera stopped by itself: the page lets go of it
    pub failed: RwSignal<Option<Why>>,
    pub power: RwSignal<Power>,
    /// what it keeps between videos (the owner's setting)
    pub between: RwSignal<Between>,
    /// the owner's voice plays here now
    pub speaking: RwSignal<bool>,
    /// it didn't: browsers play sound only on a page someone touched
    pub needs_tap: RwSignal<bool>,
}

impl Status {
    pub fn new() -> Self {
        Self {
            conn: RwSignal::new(Conn::Off),
            storage: RwSignal::new(None),
            outbox: RwSignal::new((0, 0)),
            is_recording: RwSignal::new(false),
            live: RwSignal::new(false),
            video: RwSignal::new(String::new()),
            recordings: RwSignal::new(0),
            failed: RwSignal::new(None),
            power: RwSignal::new(Power::default()),
            between: RwSignal::new(CameraSettings::default().between),
            speaking: RwSignal::new(false),
            needs_tap: RwSignal::new(false),
        }
    }

    /// Back to "not running".
    pub fn reset(&self) {
        self.conn.set(Conn::Off);
        self.storage.set(None);
        self.is_recording.set(false);
        self.live.set(false);
        self.video.set(String::new());
        self.recordings.set(0);
        self.failed.set(None);
        self.power.set(Power::default());
        self.speaking.set(false);
        self.needs_tap.set(false);
    }

    /// What waits here fills the room there is for it: the oldest of it goes.
    pub fn full(&self) -> bool {
        // a whole video goes at a time, so it hovers a little under the limit
        self.outbox.get().1 + (100 << 20) > crate::adapters::outbox::waiting::CAP
    }
}
