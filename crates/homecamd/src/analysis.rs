//! Frames in (JPEG + wall-clock time), periods out (picture + index line), as they happen.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use detect::{Closed, Detector, Grouper, Params};
use store::clock::{fmt_time, name_time};
use store::index::{self, Row};

use crate::image;
use crate::pieces::Sink;

/// The peak frame of a period: its JPEG and when it was taken (local seconds).
pub type At = (Arc<Vec<u8>>, f64);

pub struct Analyzer {
    params: Params,
    det: Detector,
    group: Grouper<At>,
    /// where periods are written
    out: PathBuf,
    /// where the recording segments are, to point each period at its segment and offset
    recordings: PathBuf,
    last_t: Option<f64>,
    pub periods: u64,
    /// the piece store (live: the agent's store), if configured
    pub sink: Option<Sink>,
}

impl Analyzer {
    pub fn new(params: Params, out: PathBuf, recordings: PathBuf) -> Self {
        Analyzer {
            det: Detector::new(&params),
            group: Grouper::new(&params),
            params,
            out,
            recordings,
            last_t: None,
            periods: 0,
            sink: None,
        }
    }

    /// One analysis frame taken at local time `t`.
    pub fn frame(&mut self, jpeg: Arc<Vec<u8>>, t: f64) {
        if self.last_t.map(|l| t - l > 5.0 || t < l).unwrap_or(false) {
            // frames stopped for a while (camera restart, recording gap): close and relearn
            self.flush();
            self.det = Detector::new(&self.params);
        }
        self.last_t = Some(t);
        let gray = match image::gray(&jpeg) {
            Ok(g) => g,
            Err(e) => {
                eprintln!("homecamd: skipping a frame that does not decode: {e}");
                return;
            }
        };
        if let Some(s) = &mut self.sink {
            s.tick(&jpeg, t);
        }
        let f = self.det.push(&gray);
        let closed = self.group.push(t, f, || (jpeg.clone(), t));
        self.close(closed);
    }

    /// Close the open period now (end of input).
    pub fn flush(&mut self) {
        let closed = self.group.flush();
        self.close(closed);
    }

    fn close(&mut self, closed: Option<Closed<At>>) {
        let Some(closed) = closed else { return };
        if let Some(s) = &mut self.sink {
            if let Err(e) = s.period(&closed) {
                eprintln!("homecamd: period not stored: {e}");
            }
        }
        let (Closed::Motion(p) | Closed::Light(p)) = &closed;
        let (name, source);
        let mut row = Row { start: p.start, end: p.end, kind: "light", peak_pct: p.max_frac * 100.0, moving_frames: p.moving, image: "", source: "", offset_s: 0.0 };
        if let (Closed::Motion(_), Some(peak)) = (&closed, &p.peak) {
            name = index::picture_name(p.start, p.end);
            let saved = index::day_dir(&self.out, p.start).map_err(image::Error::from).and_then(|day| image::picture(&peak.at.0, &peak.boxes, &day.join(&name)));
            if let Err(e) = saved {
                eprintln!("homecamd: cannot save picture {name}: {e}");
                return;
            }
            let (src, off) = segment_at(&self.recordings, peak.at.1);
            source = src;
            (row.kind, row.peak_pct, row.image, row.source, row.offset_s) = (p.kind(), peak.frac * 100.0, &name, &source, off);
            self.periods += 1;
        }
        eprintln!("homecamd: {} {}-{} {}s", row.kind, fmt_time(p.start, ':'), fmt_time(p.end, ':'), (p.end - p.start).round().max(1.0));
        if let Err(e) = index::append(&self.out, &row) {
            eprintln!("homecamd: cannot write index: {e}");
        }
    }
}

/// The recording segment that covers local time `t`, as its final name, and the offset into it.
fn segment_at(dir: &Path, t: f64) -> (String, f64) {
    let best = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            let start = name.ends_with(".mp4").then(|| name_time(&name)).flatten()?;
            (start <= t).then_some((start, name.replace(".live.mp4", ".mp4")))
        })
        .max_by(|a, b| a.0.total_cmp(&b.0));
    match best {
        Some((start, name)) => (name, t - start),
        None => (String::new(), 0.0),
    }
}
