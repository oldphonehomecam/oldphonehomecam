//! What the app gives a running camera, and what it reads from it.

use std::sync::atomic::Ordering;

use domain::Power;
use protocol::Reason;

use crate::actions::camera::Camera;
use crate::models::link_state::Stopped;
use crate::models::status::Status;
use crate::models::voice::Voice;

impl Camera {
    /// A frame's Y plane at `t_us`. Returns the JPEGs wanted of this frame.
    pub fn gray(&self, t_us: i64, y: &[u8], w: usize, h: usize, stride: usize) -> Vec<u64> {
        self.sh
            .rec()
            .gray(t_us, y, w, h, stride)
            .into_iter()
            .map(|w| w.id)
            .collect()
    }

    pub fn jpeg(&self, ask: u64, jpeg: Vec<u8>) {
        self.sh.rec().jpeg(ask, jpeg);
    }

    /// The encoder's codec config (SPS and PPS, Annex B): a new encoder of `w`×`h` starts.
    pub fn config(&self, config: &[u8], w: u32, h: u32) {
        let mut r = self.sh.rec();
        if !r.config(config, w, h) {
            r.out.failed = Some(Stopped::Encoder);
        }
    }

    /// An encoded frame (Annex B).
    pub fn sample(&self, t_us: i64, data: &[u8], key: bool) {
        self.sh.rec().sample_annexb(t_us, data, key);
    }

    /// The home computer is (also) at these addresses now: tried from the next connection.
    pub fn set_computer(&self, computer: &str) {
        *self
            .sh
            .computer
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = computer.into();
    }

    /// The device turned its frames (see [`Rec::turned`](crate::Rec::turned)).
    pub fn turned(&self) {
        self.sh.rec().turned();
    }

    /// Battery (percent, if known), charging (if known) and heat: on battery or hot the camera
    /// saves power (see [`Camera::status`]'s `encode`).
    pub fn power(&self, battery: Option<u8>, charging: Option<bool>, hot: bool) {
        self.sh.rec().power = Power {
            battery,
            charging,
            hot,
            saver: charging == Some(false) || hot,
        };
    }

    /// For the screen and the encoder.
    pub fn status(&self) -> Status {
        let (link, pieces, bytes) = self
            .sh
            .link
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone();
        let r = self.sh.rec();
        Status {
            camera: r.camera.clone(),
            link,
            encrypted: self.sh.encrypted.load(Ordering::Relaxed),
            recording: r.is_recording(),
            live: r.live,
            recordings: r.recordings,
            video: r.video.clone(),
            outbox: (pieces, bytes),
            encode: r.encode,
            power: r.power,
            failed: r.out.failed.clone(),
            orientation: r.settings.orientation,
        }
    }

    /// The next thing the owner says, or nothing for up to half a second. Asking again also says
    /// the last one is over: while one plays, others are refused.
    pub fn voice(&self) -> Option<Voice> {
        self.sh.voice.next(std::time::Duration::from_millis(500))
    }

    /// The one [`Camera::voice`] gave plays now, or why it can't.
    pub fn voiced(&self, error: Option<Reason>) {
        self.sh.voice.answer(error);
    }
}
