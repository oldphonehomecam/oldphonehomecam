//! What the encoder gives: into the open recording, or into the pre-roll.

use media::{Codec, Track};

use crate::models::out::Out;
use crate::models::video::{Gop, Smp};
use crate::services::avcc::avcc;
use crate::services::recording::state::Rec;

impl<O: Out> Rec<O> {
    /// An H.264 encoder's codec config (SPS and PPS, Annex B) for `w`×`h`: a new encoder
    /// starts. False if it is not usable.
    pub fn config(&mut self, config: &[u8], w: u32, h: u32) -> bool {
        let Some(avcc) = avcc(config) else { return false };
        self.set_track(Track {
            codec: Codec::Avc { avcc },
            width: w as u16,
            height: h as u16,
        });
        true
    }

    /// The encoder's track: a new encoder started (or the same one said it again).
    pub fn set_track(&mut self, track: Track) {
        let (w, h) = (track.width, track.height);
        if self.track.as_ref() != Some(&track) {
            self.init = Some(media::init_segment(&track));
            self.video = format!("{w}×{h}");
            self.track = Some(track);
            self.live_synced = false;
            self.cur.clear();
            self.ring.clear();
        }
    }

    /// Forget the frames of a GOP in progress (the encoder is being replaced).
    pub fn new_encoder(&mut self) {
        self.cur.clear();
        self.ring.clear();
        self.track = None;
    }

    /// An encoded H.264 frame in Annex B (Android's encoder) at `t_us`.
    pub fn sample_annexb(&mut self, t_us: i64, annexb: &[u8], key: bool) {
        self.sample(t_us, media::annexb_to_avc(annexb), key);
    }

    /// An encoded frame as the track stores it (AVC with lengths, VP9, AV1) at `t_us`.
    pub fn sample(&mut self, t_us: i64, data: Vec<u8>, key: bool) {
        if self.track.is_none() {
            return;
        }
        self.secs(t_us);
        let time = t_us - self.base.map_or(t_us, |(b, _)| b);
        if key && !self.cur.is_empty() {
            let samples = std::mem::take(&mut self.cur);
            self.gop(Gop {
                t0: samples[0].time,
                t1: time,
                samples,
            });
        }
        if self.live {
            self.send_live(&data, time, key);
        }
        if key || !self.cur.is_empty() {
            self.cur.push(Smp { data, time, key });
        }
    }

    /// A GOP is complete: into the open recording, or into the pre-roll.
    fn gop(&mut self, g: Gop) {
        if self.open.is_some() {
            self.write_chunk(&g);
            return;
        }
        self.ring.push_back(g);
        let keep_us = ((f64::from(self.settings.pre_roll_s) + 2.0) * 1e6) as i64;
        let newest = self.ring.back().map_or(0, |g| g.t1);
        while self.ring.len() > 1 && self.ring[1].t0 < newest - keep_us {
            self.ring.pop_front();
        }
    }
}
