//! What has come of a camera on the network since it was asked, and what is wrong with it.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use domain::WifiTrouble;

/// What has come of a camera on the network since it was asked, and what ffmpeg said is wrong.
pub(crate) struct Seen {
    pub(crate) started: Instant,
    /// the last frame of video, and the last picture looked at
    pub(crate) last: Mutex<[Option<Instant>; 2]>,
    pub(crate) why: Mutex<Option<WifiTrouble>>,
}

impl Seen {
    pub(crate) fn new() -> Arc<Self> {
        Arc::new(Self {
            started: Instant::now(),
            last: Mutex::default(),
            why: Mutex::default(),
        })
    }

    pub(crate) fn video(&self) {
        self.last.lock().expect("seen lock")[0] = Some(Instant::now());
    }

    pub(crate) fn picture(&self) {
        self.last.lock().expect("seen lock")[1] = Some(Instant::now());
        *self.why.lock().expect("why lock") = None;
    }

    pub(crate) fn wrong(&self, t: WifiTrouble) {
        *self.why.lock().expect("why lock") = Some(t);
    }

    /// Both have come.
    pub(crate) fn all(&self) -> bool {
        self.last.lock().expect("seen lock").iter().all(Option::is_some)
    }

    /// Why a camera gives nothing: `None` while it does, or while it's too early to say. `before`: what
    /// it was until now, unless ffmpeg knows better.
    pub(crate) fn trouble(&self, dead: bool, before: Option<WifiTrouble>) -> Option<WifiTrouble> {
        let late = self
            .last
            .lock()
            .expect("seen lock")
            .iter()
            .any(|l| l.unwrap_or(self.started).elapsed() > QUIET);
        (dead || late).then(|| {
            self.why
                .lock()
                .expect("why lock")
                .or(before)
                .unwrap_or(WifiTrouble::NoVideo)
        })
    }
}

/// A camera on the network that gave no picture for this long gives none.
pub(crate) const QUIET: Duration = Duration::from_secs(20);
