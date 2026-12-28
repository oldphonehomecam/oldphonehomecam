//! A recording closes: its record, its picture, and where its video ends.

use detect::Closed;
use domain::{Kind, Ms, Recording};

use crate::models::out::Out;
use crate::services::recording::state::Rec;

impl<O: Out> Rec<O> {
    /// Stop recording: a recording still open is finished now.
    pub fn stop(&mut self) {
        // finished as the grouper sees it now: movement (to its last moving frame), light, or nothing
        let closed = self.looking.grouper.flush();
        self.close_recording(closed.as_ref());
    }

    /// The grouper closed the recording: `None` if it was nothing.
    pub(super) fn close_recording(&mut self, closed: Option<&Closed<u32>>) {
        let Some(open) = self.open.take() else { return };
        self.out.open(None);
        let peaks = std::mem::take(&mut self.looking.peaks);
        let mut rec = match closed {
            Some(c) => recording_of(&self.home_id, &self.camera, c, |t| self.utc(t)),
            None => Recording {
                kind: "none".into(),
                ..open.rec.clone()
            },
        };
        rec.id.clone_from(&open.rec.id);
        (rec.open, rec.rev) = (false, open.rec.rev + 1);
        // the video ends with the post-roll; light changes and nothing keep no video
        let keep = match &closed {
            Some(Closed::Motion(p)) => self.utc(p.end + f64::from(self.settings.post_roll_s)),
            _ => 0,
        };
        rec.video_end = Some(keep);
        for c in open.chunks.iter().filter(|c| c.t0 > keep) {
            self.out.remove(c);
        }
        if let Some(Closed::Motion(p)) = &closed {
            if let Some((t, jpeg)) = p.peak.as_ref().and_then(|k| peaks.get(&k.at)) {
                let at = self.utc(*t);
                let pic = self.piece(Kind::Picture, at, at, Some(&rec.id), 0, jpeg);
                rec.picture = Some(pic.hash.clone());
                let jpeg = jpeg.clone();
                self.out.put(&pic, &jpeg);
            }
            // the video's shape: the track it opened with (a new encoder may have started since)
            if open.rec.codec.is_some() {
                (rec.codec, rec.width, rec.height) = (open.rec.codec.clone(), open.rec.width, open.rec.height);
            } else if let Some(t) = &self.track {
                (rec.codec, rec.width, rec.height) = (Some(t.codec_string()), u32::from(t.width), u32::from(t.height));
            }
            self.recordings += 1;
        }
        self.record(&rec);
    }
}

/// The record of a recording the grouper closed; `utc` turns its times into UTC ms. Picture and
/// video details are filled in by the caller.
pub fn recording_of<S>(home_id: &str, camera: &str, closed: &Closed<S>, utc: impl Fn(f64) -> Ms) -> Recording {
    let (p, kind) = match closed {
        Closed::Motion(p) => (p, p.kind()),
        Closed::Light(p) => (p, "light"),
    };
    let start = utc(p.start);
    let mut rec = Recording {
        id: Recording::id_for(start),
        home_id: home_id.into(),
        camera: camera.into(),
        start,
        end: utc(p.end),
        open: false,
        rev: 0,
        kind: kind.into(),
        peak_pct: p.max_frac * 100.0,
        moving_frames: p.moving,
        boxes: vec![],
        picture: None,
        codec: None,
        width: 0,
        height: 0,
        video_end: None,
        recognition: None,
    };
    if let (Closed::Motion(_), Some(peak)) = (closed, &p.peak) {
        rec.peak_pct = peak.frac * 100.0;
        rec.boxes = peak
            .boxes
            .iter()
            .map(detect::box_fraction)
            .map(|[x, y, w, h]| [x as f32, y as f32, (x + w) as f32, (y + h) as f32])
            .collect();
    }
    rec
}
