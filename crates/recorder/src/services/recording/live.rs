//! Live video for viewers.

use media::Sample;

use crate::models::out::Out;
use crate::services::recording::state::Rec;

/// Live frames waiting for the link past this many bytes: drop until the next keyframe.
const LIVE_BACKLOG: usize = 2 << 20;

impl<O: Out> Rec<O> {
    /// Live video for viewers: the init segment, then one fragment per frame from a keyframe on.
    pub(super) fn send_live(&mut self, data: &[u8], time: i64, key: bool) {
        if self.out.live_backlog() > LIVE_BACKLOG {
            self.live_synced = false; // congested: drop until the next keyframe
            return;
        }
        let send = |out: &mut O, bytes: &[u8], init: bool, key: bool| {
            for f in protocol::live_frames(&self.home_id, &self.camera, bytes, init, key, Some(time)) {
                out.live(f);
            }
        };
        if !self.live_synced {
            if !key {
                return;
            }
            let Some(init) = &self.init else { return };
            send(&mut self.out, init, true, false);
            self.live_synced = true;
        }
        self.live_seq += 1;
        let dur = (1e6 / f64::from(self.eff().fps.max(1))) as u32;
        let frag = media::fragment(
            self.live_seq,
            &[Sample {
                data,
                time,
                duration: dur,
                key,
            }],
        );
        send(&mut self.out, &frag, false, key);
    }

    /// Start or stop sending live video.
    pub const fn set_live(&mut self, on: bool) {
        self.live = on;
        self.live_synced = false;
    }
}
