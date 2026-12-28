//! The detector looks at a frame twice a second, and says when a recording opens and closes.

use detect::{Detector, Params};
use domain::{Between, Kind};

use crate::models::out::{Out, Want};
use crate::services::recording::looking::Ask;
use crate::services::recording::state::Rec;
use crate::services::shrink::shrink;

impl<O: Out> Rec<O> {
    /// The picture changes all at once, not the room: the device turned its frames (they follow
    /// its screen), or the camera opened again (its exposure settles). The detector skips 1.5 s
    /// of looks, then starts over from the picture then.
    pub const fn turned(&mut self) {
        self.looking.turning = 4;
    }

    /// Is it time to look at a frame (twice a second)? Lets a device skip making gray frames.
    pub fn wants_gray(&self, t_us: i64) -> bool {
        match self.base {
            Some((b, _)) => (t_us - b) as f64 / 1e6 >= self.looking.next_det,
            None => true,
        }
    }

    /// A gray frame (the Y plane, or already `detect::W`×`detect::H`) at `t_us`: looked at twice
    /// a second. Returns the JPEGs wanted of this very frame (answer each with [`Rec::jpeg`]).
    pub fn gray(&mut self, t_us: i64, y: &[u8], w: usize, h: usize, stride: usize) -> Vec<Want> {
        let t = self.secs(t_us);
        if t < self.looking.next_det {
            return vec![];
        }
        self.looking.next_det = t + 0.5;
        if self.looking.turning > 0 {
            self.looking.turning -= 1;
            if self.looking.turning > 0 {
                return vec![];
            }
            self.looking.det = Detector::new(&Params::default());
        }
        let f = if w == detect::W && h == detect::H && stride == w {
            self.looking.det.push(y)
        } else {
            self.looking.det.push(&shrink(y, w, h, stride))
        };
        let was = self.looking.grouper.is_open();
        let pid = self.looking.next_peak;
        let mut became_peak = false;
        let closed = self.looking.grouper.push(t, f, || {
            became_peak = true;
            pid
        });
        let mut asks = vec![];
        if became_peak {
            self.looking.next_peak += 1;
            asks.push(Want {
                id: self.ask(Ask::Peak(pid, t)),
                still: false,
            });
        }
        // a recording that reached its longest closes and the next opens in the same step
        if was && (closed.is_some() || !self.looking.grouper.is_open()) {
            self.close_recording(closed.as_ref());
        }
        if self.looking.grouper.is_open() && self.open.is_none() {
            self.open_recording(t);
        }
        if self.open.is_none() {
            let e = self.eff();
            self.encode = (e.max_height, e.fps);
        }
        if let Between::Pictures { every_s } = self.settings.between {
            if t - self.looking.last_still >= f64::from(every_s) {
                self.looking.last_still = t;
                let at = self.utc(t);
                asks.push(Want {
                    id: self.ask(Ask::Still(at)),
                    still: true,
                });
            }
        }
        asks
    }

    pub(super) fn ask(&mut self, a: Ask) -> u64 {
        let id = self.looking.next_ask;
        self.looking.next_ask += 1;
        self.looking.asks.insert(id, a);
        id
    }

    /// The JPEG for ask `id`.
    pub fn jpeg(&mut self, id: u64, jpeg: Vec<u8>) {
        match self.looking.asks.remove(&id) {
            Some(Ask::Peak(pid, t)) => {
                self.looking.peaks.insert(pid, (t, jpeg));
            }
            Some(Ask::Still(at)) => {
                let p = self.piece(Kind::Still, at, at, None, 0, &jpeg);
                self.out.put(&p, &jpeg);
            }
            None => {}
        }
    }
}
