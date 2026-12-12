//! The recording, as the web camera does it (web/src/camera.rs): the encoder runs all the time
//! (a keyframe every 2 s, one GOP per chunk piece) and the last GOPs wait in memory as the
//! pre-roll. The detector looks at 2 frames a second. When something changes, a period opens: an
//! open record goes out, then the pre-roll and every GOP after it, as they are made. The grouper
//! decides when the period closes; the closed record then says where the clip ends, and stores
//! drop the chunks past it.
//!
//! Times from the host are microseconds on one monotonic clock (the camera's frame timestamps,
//! which the encoder's output keeps); the first one seen is "now" in UTC.

use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::Sender;
use std::sync::Arc;

use detect::{Closed, Detector, Grouper, Params};
use media::{Codec, Sample, Track};
use proto::{Between, CameraSettings, Kind, Ms, Period, Piece, Power};

use crate::outbox::Outbox;

/// Quality while saving power: on battery, or hot.
const SAVER_HEIGHT: u32 = 720;
const SAVER_FPS: u32 = 10;

/// Live frames waiting for the link past this many bytes: drop until the next keyframe.
const LIVE_BACKLOG: usize = 2 << 20;

struct Smp {
    data: Vec<u8>,
    time: i64,
    key: bool,
}

/// One keyframe and the frames up to the next (µs since the first frame).
struct Gop {
    t0: i64,
    t1: i64,
    samples: Vec<Smp>,
}

impl Gop {
    fn fragment(&self, seq: u32) -> Vec<u8> {
        let samples: Vec<Sample> = self
            .samples
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let next = self.samples.get(i + 1).map(|n| n.time).unwrap_or(self.t1);
                Sample { data: &s.data, time: s.time, duration: (next - s.time).max(1) as u32, key: s.key }
            })
            .collect();
        media::fragment(seq, &samples)
    }
}

struct Open {
    rec: Period,
    seq: u32,
    chunks: Vec<Piece>,
}

/// A JPEG the host was asked for.
enum Ask {
    Peak(u32, f64),
    Still(Ms),
}

/// Where live frames go: the link's queue, and how many bytes wait in it.
#[derive(Clone)]
pub struct LiveTx {
    pub tx: Sender<Vec<u8>>,
    pub queued: Arc<AtomicUsize>,
}

pub struct Rec {
    pub site: String,
    pub camera: String,
    pub settings: CameraSettings,
    pub power: Power,
    /// the encoder size and rate the host should run: follows [`Rec::eff`] while no period is open
    pub encode: (u32, u32),
    /// first frame: (µs on the host's clock, UTC ms)
    base: Option<(i64, Ms)>,
    det: Detector,
    grouper: Grouper<u32>,
    next_det: f64,
    track: Option<Track>,
    init: Option<Vec<u8>>,
    cur: Vec<Smp>,
    ring: VecDeque<Gop>,
    open: Option<Open>,
    peaks: HashMap<u32, (f64, Vec<u8>)>,
    next_peak: u32,
    asks: HashMap<u64, Ask>,
    next_ask: u64,
    last_still: f64,
    pub live: Option<LiveTx>,
    live_synced: bool,
    live_seq: u32,
    pub periods: u32,
    pub video: String,
    pub failed: String,
    outbox: Arc<Outbox>,
    /// where an open period is remembered, to finish it if the app dies
    open_file: PathBuf,
}

fn now_ms() -> Ms {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as Ms).unwrap_or(0)
}

/// The settings in use: the owner's, lowered while saving power.
pub fn effective(s: CameraSettings, p: Power) -> CameraSettings {
    let mut s = s;
    if p.saver {
        s.max_height = s.max_height.min(SAVER_HEIGHT);
        s.fps = s.fps.min(SAVER_FPS);
    }
    s
}

/// Average `y` (a `w`×`h` plane, rows `stride` apart) down to the detector's size.
pub fn shrink(y: &[u8], w: usize, h: usize, stride: usize) -> Vec<u8> {
    let (tw, th) = (detect::W, detect::H);
    let mut out = vec![0u8; tw * th];
    if w == 0 || h == 0 || y.len() < (h - 1) * stride + w {
        return out;
    }
    for ty in 0..th {
        let (y0, y1) = (ty * h / th, ((ty + 1) * h / th).max(ty * h / th + 1));
        for tx in 0..tw {
            let (x0, x1) = (tx * w / tw, ((tx + 1) * w / tw).max(tx * w / tw + 1));
            let mut sum = 0u32;
            for row in y0..y1 {
                sum += y[row * stride + x0..row * stride + x1].iter().map(|&v| v as u32).sum::<u32>();
            }
            out[ty * tw + tx] = (sum / ((y1 - y0) * (x1 - x0)) as u32) as u8;
        }
    }
    out
}

/// avcC from an H.264 encoder's codec config (SPS and PPS, Annex B).
pub fn avcc(config: &[u8]) -> Option<Vec<u8>> {
    let avc = media::annexb_to_avc(config);
    let (mut sps, mut pps) = (None, None);
    let mut i = 0;
    while i + 4 <= avc.len() {
        let n = u32::from_be_bytes(avc[i..i + 4].try_into().ok()?) as usize;
        let nal = avc.get(i + 4..i + 4 + n)?;
        match nal.first().map(|b| b & 0x1f) {
            Some(7) => sps = Some(nal),
            Some(8) => pps = Some(nal),
            _ => {}
        }
        i += 4 + n;
    }
    let (sps, pps) = (sps?, pps?);
    if sps.len() < 4 {
        return None;
    }
    let mut out = vec![1, sps[1], sps[2], sps[3], 0xff, 0xe1];
    out.extend_from_slice(&(sps.len() as u16).to_be_bytes());
    out.extend_from_slice(sps);
    out.push(1);
    out.extend_from_slice(&(pps.len() as u16).to_be_bytes());
    out.extend_from_slice(pps);
    Some(out)
}

impl Rec {
    pub fn new(site: &str, camera: &str, settings: CameraSettings, outbox: Arc<Outbox>, open_file: PathBuf) -> Rec {
        let params = Params::default();
        let rec = Rec {
            site: site.into(),
            camera: camera.into(),
            settings,
            power: Power::default(),
            encode: (settings.max_height, settings.fps),
            base: None,
            det: Detector::new(&params),
            grouper: Grouper::new(&params),
            next_det: 0.0,
            track: None,
            init: None,
            cur: vec![],
            ring: VecDeque::new(),
            open: None,
            peaks: HashMap::new(),
            next_peak: 0,
            asks: HashMap::new(),
            next_ask: 1,
            last_still: f64::MIN,
            live: None,
            live_synced: false,
            live_seq: 0,
            periods: 0,
            video: String::new(),
            failed: String::new(),
            outbox,
            open_file,
        };
        // a period the app was recording when it died: closed where its chunks end
        if let Some(mut p) = std::fs::read(&rec.open_file).ok().and_then(|b| serde_json::from_slice::<Period>(&b).ok()) {
            if p.site == rec.site && p.camera == rec.camera {
                (p.open, p.rev) = (false, p.rev + 1);
                rec.record(&p);
            }
        }
        let _ = std::fs::remove_file(&rec.open_file);
        rec
    }

    pub fn eff(&self) -> CameraSettings {
        effective(self.settings, self.power)
    }

    pub fn recording(&self) -> bool {
        self.open.is_some()
    }

    /// Seconds since the first frame.
    fn secs(&mut self, t_us: i64) -> f64 {
        let (b, _) = *self.base.get_or_insert((t_us, now_ms()));
        (t_us - b) as f64 / 1e6
    }

    fn utc(&self, t: f64) -> Ms {
        self.base.map(|(_, u)| u).unwrap_or(0) + (t * 1000.0).round() as Ms
    }

    fn utc_us(&self, us: i64) -> Ms {
        self.base.map(|(_, u)| u).unwrap_or(0) + us / 1000
    }

    fn put(&mut self, p: Piece, bytes: &[u8]) {
        if let Err(e) = self.outbox.put(&p, bytes) {
            self.failed = format!("storage: {e}");
        }
    }

    fn piece(&self, kind: Kind, t0: Ms, t1: Ms, period: Option<&str>, seq: u32, bytes: &[u8]) -> Piece {
        Piece::new(&self.site, &self.camera, kind, t0, t1, period, seq, bytes)
    }

    fn record(&self, rec: &Period) {
        let json = serde_json::to_vec(rec).expect("records serialize");
        let p = self.piece(Kind::Period, rec.start, rec.end, Some(&rec.id), rec.rev, &json);
        let _ = self.outbox.put(&p, &json);
    }

    fn remember_open(&self, rec: Option<&Period>) {
        match rec {
            Some(r) => {
                let _ = std::fs::write(&self.open_file, serde_json::to_vec(r).unwrap_or_default());
            }
            None => {
                let _ = std::fs::remove_file(&self.open_file);
            }
        }
    }

    /// Stop recording: a period still open ends where its chunks do.
    pub fn stop(&mut self) {
        if let Some(o) = self.open.take() {
            let rec = Period { open: false, rev: o.rec.rev + 1, ..o.rec };
            self.record(&rec);
            self.remember_open(None);
        }
    }

    /// The encoder's codec config (SPS and PPS, Annex B) for `w`×`h`: a new encoder starts.
    pub fn config(&mut self, config: &[u8], w: u32, h: u32) {
        let Some(avcc) = avcc(config) else {
            self.failed = "the video encoder gave no usable H.264 setup".into();
            return;
        };
        let track = Track { codec: Codec::Avc { avcc }, width: w as u16, height: h as u16 };
        if self.track.as_ref() != Some(&track) {
            self.init = Some(media::init_segment(&track));
            self.video = format!("{w}×{h}");
            self.track = Some(track);
            self.live_synced = false;
        }
        self.cur.clear();
        self.ring.clear();
    }

    /// An encoded frame (Annex B) at `t_us`.
    pub fn sample(&mut self, t_us: i64, annexb: &[u8], key: bool) {
        if self.track.is_none() {
            return;
        }
        self.secs(t_us);
        let time = t_us - self.base.map(|(b, _)| b).unwrap_or(t_us);
        let data = media::annexb_to_avc(annexb);
        if key && !self.cur.is_empty() {
            let samples = std::mem::take(&mut self.cur);
            self.gop(Gop { t0: samples[0].time, t1: time, samples });
        }
        if self.live.is_some() {
            self.send_live(&data, time, key);
        }
        if key || !self.cur.is_empty() {
            self.cur.push(Smp { data, time, key });
        }
    }

    /// A GOP is complete: into the open period, or into the pre-roll.
    fn gop(&mut self, g: Gop) {
        if self.open.is_some() {
            self.write_chunk(&g);
            return;
        }
        self.ring.push_back(g);
        let keep_us = ((self.settings.pre_roll_s as f64 + 2.0) * 1e6) as i64;
        let newest = self.ring.back().map(|g| g.t1).unwrap_or(0);
        while self.ring.len() > 1 && self.ring[1].t0 < newest - keep_us {
            self.ring.pop_front();
        }
    }

    fn write_chunk(&mut self, g: &Gop) {
        let Some((id, seq)) = self.open.as_mut().map(|o| {
            o.seq += 1;
            (o.rec.id.clone(), o.seq)
        }) else {
            return;
        };
        let (t0, t1) = (self.utc_us(g.t0), self.utc_us(g.t1));
        if seq == 1 {
            if let Some(init) = &self.init {
                let bytes = media::tag_init(init, &id);
                let p = self.piece(Kind::Init, t0, t0, Some(&id), 0, &bytes);
                self.put(p, &bytes);
            }
        }
        let bytes = g.fragment(seq);
        let p = self.piece(Kind::Chunk, t0, t1, Some(&id), seq, &bytes);
        if let Some(o) = &mut self.open {
            o.chunks.push(p.clone());
            o.rec.end = o.rec.end.max(t1);
        }
        let rec = self.open.as_ref().map(|o| o.rec.clone());
        self.remember_open(rec.as_ref());
        self.put(p, &bytes);
    }

    fn open_period(&mut self, t: f64) {
        let start = self.utc(t);
        let (codec, width, height) = match &self.track {
            Some(tr) => (Some(tr.codec_string()), tr.width as u32, tr.height as u32),
            None => (None, 0, 0),
        };
        let rec = Period {
            id: Period::id_for(start),
            site: self.site.clone(),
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
            clip_end: None,
        };
        self.record(&rec);
        self.remember_open(Some(&rec));
        self.open = Some(Open { rec, seq: 0, chunks: vec![] });
        let from = ((t - self.settings.pre_roll_s as f64) * 1e6) as i64;
        let ring: Vec<Gop> = self.ring.drain(..).filter(|g| g.t1 > from).collect();
        for g in &ring {
            self.write_chunk(g);
        }
    }

    /// The grouper closed the period: `None` if it was nothing.
    fn close_period(&mut self, closed: Option<Closed<u32>>) {
        let Some(open) = self.open.take() else { return };
        self.remember_open(None);
        let peaks = std::mem::take(&mut self.peaks);
        let mut rec = match &closed {
            Some(c) => Period::from_closed(&self.site, &self.camera, c, |t| self.utc(t)),
            None => Period { kind: "none".into(), ..open.rec.clone() },
        };
        rec.id = open.rec.id.clone();
        (rec.open, rec.rev) = (false, open.rec.rev + 1);
        // the clip ends with the post-roll; light changes and nothing keep no clip
        let keep = match &closed {
            Some(Closed::Motion(p)) => self.utc(p.end + self.settings.post_roll_s as f64),
            _ => 0,
        };
        rec.clip_end = Some(keep);
        for c in open.chunks.iter().filter(|c| c.t0 > keep) {
            self.outbox.remove(c);
        }
        if let Some(Closed::Motion(p)) = &closed {
            if let Some((t, jpeg)) = p.peak.as_ref().and_then(|k| peaks.get(&k.at)) {
                let at = self.utc(*t);
                let pic = self.piece(Kind::Picture, at, at, Some(&rec.id), 0, jpeg);
                rec.picture = Some(pic.hash.clone());
                let jpeg = jpeg.clone();
                self.put(pic, &jpeg);
            }
            if let Some(t) = &self.track {
                (rec.codec, rec.width, rec.height) = (Some(t.codec_string()), t.width as u32, t.height as u32);
            }
            self.periods += 1;
        }
        self.record(&rec);
    }

    /// A gray frame (the Y plane) at `t_us`: looked at twice a second. Returns the JPEGs wanted
    /// of this very frame (answer each with [`Rec::jpeg`]).
    pub fn gray(&mut self, t_us: i64, y: &[u8], w: usize, h: usize, stride: usize) -> Vec<u64> {
        let t = self.secs(t_us);
        if t < self.next_det {
            return vec![];
        }
        self.next_det = t + 0.5;
        let f = self.det.push(&shrink(y, w, h, stride));
        let was = self.grouper.is_open();
        let pid = self.next_peak;
        let mut became_peak = false;
        let closed = self.grouper.push(t, f, || {
            became_peak = true;
            pid
        });
        let mut asks = vec![];
        if became_peak {
            self.next_peak += 1;
            asks.push(self.ask(Ask::Peak(pid, t)));
        }
        // a period that reached its longest closes and the next opens in the same step
        if was && (closed.is_some() || !self.grouper.is_open()) {
            self.close_period(closed);
        }
        if self.grouper.is_open() && self.open.is_none() {
            self.open_period(t);
        }
        if self.open.is_none() {
            let e = self.eff();
            self.encode = (e.max_height, e.fps);
        }
        if let Between::Pictures { every_s } = self.settings.between {
            if t - self.last_still >= every_s as f64 {
                self.last_still = t;
                let at = self.utc(t);
                asks.push(self.ask(Ask::Still(at)));
            }
        }
        asks
    }

    fn ask(&mut self, a: Ask) -> u64 {
        let id = self.next_ask;
        self.next_ask += 1;
        self.asks.insert(id, a);
        id
    }

    /// The JPEG for ask `id`.
    pub fn jpeg(&mut self, id: u64, jpeg: Vec<u8>) {
        match self.asks.remove(&id) {
            Some(Ask::Peak(pid, t)) => {
                self.peaks.insert(pid, (t, jpeg));
            }
            Some(Ask::Still(at)) => {
                let p = self.piece(Kind::Still, at, at, None, 0, &jpeg);
                self.put(p, &jpeg);
            }
            None => {}
        }
    }

    /// Live video for watchers: the init segment, then one fragment per frame from a keyframe on.
    fn send_live(&mut self, data: &[u8], time: i64, key: bool) {
        let Some(live) = self.live.clone() else { return };
        if live.queued.load(Ordering::Relaxed) > LIVE_BACKLOG {
            self.live_synced = false; // congested: drop until the next keyframe
            return;
        }
        let send = |bytes: &[u8], init: bool, key: bool| {
            for f in proto::live_frames(&self.site, &self.camera, bytes, init, key, Some(time)) {
                live.queued.fetch_add(f.len(), Ordering::Relaxed);
                let _ = live.tx.send(f);
            }
        };
        if !self.live_synced {
            if !key {
                return;
            }
            let Some(init) = &self.init else { return };
            send(init, true, false);
            self.live_synced = true;
        }
        self.live_seq += 1;
        let dur = (1e6 / self.eff().fps.max(1) as f64) as u32;
        let frag = media::fragment(self.live_seq, &[Sample { data, time, duration: dur, key }]);
        send(&frag, false, key);
    }

    /// Start or stop sending live video.
    pub fn set_live(&mut self, live: Option<LiveTx>) {
        self.live = live;
        self.live_synced = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn avcc_from_sps_and_pps() {
        let cfg = [0, 0, 0, 1, 0x67, 0x64, 0x00, 0x1f, 0xac, 0, 0, 0, 1, 0x68, 0xee, 0x3c, 0x80];
        let a = avcc(&cfg).unwrap();
        assert_eq!(&a[..6], &[1, 0x64, 0x00, 0x1f, 0xff, 0xe1]);
        assert_eq!(&a[6..8], &[0, 5]);
        assert_eq!(a[13], 1);
        assert_eq!(&a[14..16], &[0, 4]);
    }

    #[test]
    fn shrink_averages_blocks() {
        let (w, h, stride) = (640, 368, 700);
        let y = vec![100u8; stride * h];
        let s = shrink(&y, w, h, stride);
        assert_eq!(s.len(), detect::W * detect::H);
        assert!(s.iter().all(|&v| v == 100));
    }
}
