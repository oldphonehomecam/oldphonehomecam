//! Keeps something recording: starts it, starts it again when it ends, and changes how when the camera or
//! the owner asks for something else.

use std::sync::Arc;
use std::time::{Duration, Instant};

use domain::{CameraSettings, WifiTrouble};
use recorder::Camera;

use crate::actions::camera::kept::Own;
use crate::actions::camera::made::Run;
use crate::actions::camera::running::Running;
use crate::actions::camera::seen::Seen;
use crate::adapters::ffmpeg::encoder::Encoder;
use crate::config::camera::settings::{Config, Input};
use crate::models::rtsp::source::Source;

/// After a wrong login: cameras lock out who tries too often.
pub(crate) const LOGIN_REST: Duration = Duration::from_secs(300);

/// What records now, and what is known of it.
pub(crate) struct Recording<'a> {
    c: &'a Config,
    camera: Arc<Camera>,
    enc: Encoder,
    clock: Instant,
    pub(super) run: Option<Running>,
    pub(super) seen: Arc<Seen>,
    retry_at: Instant,
    /// a camera on the network
    pub(super) wifi: Option<&'a Source>,
    /// what's wrong with it, for the home computer that runs this
    pub(super) trouble: Option<WifiTrouble>,
    /// the home computer heard about it
    pub(super) told: bool,
    /// whose own video can't be kept
    pub(super) unfit: bool,
}

impl<'a> Recording<'a> {
    pub(crate) fn new(c: &'a Config, camera: Arc<Camera>, enc: Encoder) -> Self {
        let wifi = if let Input::Wifi(s) = &c.input { Some(s) } else { None };
        Self {
            c,
            camera,
            enc,
            clock: Instant::now(),
            run: None,
            seen: Seen::new(),
            retry_at: Instant::now(),
            wifi,
            trouble: None,
            told: false,
            unfit: false,
        }
    }

    /// Look at it once. `want`: the height and rate the recording asks for; `recording`: one is open now.
    pub(crate) fn look(&mut self, want: (u32, u32), recording: bool) {
        let dead = self.ended();
        self.see_unfit();
        // its own, unless the owner wants it smaller
        let own = self
            .wifi
            .filter(|s| !self.unfit && (want.0 >= CameraSettings::default().max_height || want.0 >= s.size.1));
        let change = self.run.as_ref().is_some_and(|r| match r {
            Running::Made(r) => own.is_some() || r.encode != want,
            Running::Kept(_) => own.is_none(),
        }) && !recording;
        if dead || change {
            if dead {
                self.rest();
            }
            self.stop();
        }
        if self.run.is_none() && Instant::now() >= self.retry_at {
            self.start(own, want);
        }
    }

    /// After it ended: waits a little before starting again, long after a wrong login.
    fn rest(&mut self) {
        let rest = if self.trouble == Some(WifiTrouble::Login) {
            LOGIN_REST
        } else {
            Duration::from_secs(5)
        };
        eprintln!(
            "homecamd camera: ffmpeg stopped; starting it again in {} s",
            rest.as_secs()
        );
        self.retry_at = Instant::now() + rest;
    }

    fn start(&mut self, own: Option<&Source>, want: (u32, u32)) {
        self.seen = Seen::new();
        let clock = self.clock;
        let now_us = move || clock.elapsed().as_micros() as i64;
        let started = match own {
            Some(s) => Own::start(&self.c.ffmpeg, &self.c.dir, s, &self.camera, &self.seen, now_us).map(Running::Kept),
            None => Run::start(self.c, &self.enc, &self.camera, &self.seen, want, now_us()).map(Running::Made),
        };
        match started {
            Ok(r) => self.run = Some(r),
            Err(e) => {
                eprintln!("homecamd camera: {e}; trying again in 10 s");
                self.retry_at = Instant::now() + Duration::from_secs(10);
            }
        }
    }

    pub(crate) fn stop(&mut self) {
        if let Some(r) = self.run.take() {
            r.stop();
        }
    }
}
