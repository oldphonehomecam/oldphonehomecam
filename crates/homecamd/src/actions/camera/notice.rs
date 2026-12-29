//! Notices what went wrong with what records: it ended, a camera on the network gives nothing, or that
//! camera's own video can't be kept. What is wrong with a camera on the network is told to the home computer.

use std::io::Write;

use crate::actions::camera::keep_recording::Recording;
use crate::actions::camera::running::Running;

impl Recording<'_> {
    /// Did it end, or does a camera on the network give nothing? Says so to the home computer.
    pub(super) fn ended(&mut self) -> bool {
        let mut dead = self.run.as_mut().is_some_and(Running::ended);
        if self.run.is_some() && self.wifi.is_some() {
            let now = self.seen.trouble(dead, self.trouble);
            // it's there again only once it gave something
            let sure = now.is_some() || self.seen.all();
            if sure && !(self.told && now == self.trouble) {
                (self.trouble, self.told) = (now, true);
                // a home computer that is gone doesn't listen
                let _ = writeln!(std::io::stdout(), "{}", serde_json::to_string(&now).expect("a word"));
            }
            dead |= now.is_some();
        }
        dead
    }

    /// Its own video can't be kept: it is made again from now on.
    pub(super) fn see_unfit(&mut self) {
        if let Some(why) = self
            .run
            .as_ref()
            .and_then(|r| if let Running::Kept(o) = r { o.unfit() } else { None })
        {
            if !self.unfit {
                eprintln!(
                    "homecamd camera: its own video can't be kept ({why}): making it again, which takes more work"
                );
            }
            self.unfit = true;
        }
    }
}
