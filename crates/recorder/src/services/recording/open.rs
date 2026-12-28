//! A recording opens.

use domain::Recording;

use crate::models::out::Out;
use crate::models::video::Gop;
use crate::services::recording::state::{Open, Rec};

impl<O: Out> Rec<O> {
    pub(super) fn open_recording(&mut self, t: f64) {
        let start = self.utc(t);
        let (codec, width, height) = match &self.track {
            Some(tr) => (Some(tr.codec_string()), u32::from(tr.width), u32::from(tr.height)),
            None => (None, 0, 0),
        };
        let rec = Recording {
            id: Recording::id_for(start),
            home_id: self.home_id.clone(),
            camera: self.camera.clone(),
            start,
            end: start,
            open: true,
            rev: 0,
            kind: "motion".into(),
            peak_pct: 0.0,
            moving_frames: 0,
            boxes: vec![],
            picture: None,
            codec,
            width,
            height,
            video_end: None,
            recognition: None,
        };
        self.record(&rec);
        self.out.open(Some(&rec));
        self.open = Some(Open {
            rec,
            seq: 0,
            chunks: vec![],
        });
        let from = ((t - f64::from(self.settings.pre_roll_s)) * 1e6) as i64;
        let ring: Vec<Gop> = self.ring.drain(..).filter(|g| g.t1 > from).collect();
        for g in &ring {
            self.write_chunk(g);
        }
    }
}
