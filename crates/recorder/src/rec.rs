//! The recording of every camera (browser, Android, Linux): the encoder runs all the time
//! (a keyframe every 2 s, one GOP per chunk piece) and the last GOPs wait in memory as the
//! pre-roll. The detector looks at 2 frames a second. When something changes, a recording opens: an
//! open record goes out, then the pre-roll and every GOP after it, as they are made. The grouper
//! decides when the recording closes; the closed record then says where the video ends, and stores
//! drop the chunks past it.
//!
//! Times from the device are microseconds on one monotonic clock (the camera's frame
//! timestamps, which the encoder's output keeps); the first one seen is "now" in UTC.
//!
//! The recording touches no files, clocks or sockets itself: the device gives it an [`Out`]
//! (native: files and a thread; the browser: OPFS and its link).

use std::collections::{HashMap, VecDeque};

use detect::{Closed, Detector, Grouper, Params};
use domain::{Between, CameraSettings, Kind, Ms, Piece, Power, Recording};
use media::{Codec, Sample, Track};

/// What the recording needs from its device.
pub trait Out {
    /// Keep a piece until the home computer has it.
    fn put(&mut self, p: &Piece, bytes: &[u8]);
    /// Drop a piece (a chunk past its video's end; it may be sent already).
    fn remove(&mut self, p: &Piece);
    /// Remember the open recording (`None`: none), to finish it after a crash ([`Rec::recover`]).
    fn open(&mut self, rec: Option<&Recording>);
    /// A live frame for viewers.
    fn live(&mut self, frame: Vec<u8>);
    /// Bytes of live video still waiting to go out.
    fn live_backlog(&self) -> usize;
    /// UTC now, ms.
    fn now_ms(&self) -> Ms;
}

/// A JPEG the recording wants of the frame it was just given: the peak of a recording (best
/// quality) or a still between recordings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Want {
    pub id: u64,
    pub still: bool,
}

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
        let samples: Vec<Sample<'_>> = self
            .samples
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let next = self.samples.get(i + 1).map_or(self.t1, |n| n.time);
                Sample { data: &s.data, time: s.time, duration: (next - s.time).max(1) as u32, key: s.key }
            })
            .collect();
        media::fragment(seq, &samples)
    }
}

struct Open {
    rec: Recording,
    seq: u32,
    chunks: Vec<Piece>,
}

/// A JPEG the host was asked for.
enum Ask {
    Peak(u32, f64),
    Still(Ms),
}

pub struct Rec<O: Out> {
    pub out: O,
    pub home_id: String,
    pub camera: String,
    pub settings: CameraSettings,
    pub power: Power,
    /// the encoder size and rate the host should run: follows [`Rec::eff`] while no recording is open
    pub encode: (u32, u32),
    /// first frame: (µs on the host's clock, UTC ms)
    base: Option<(i64, Ms)>,
    det: Detector,
    grouper: Grouper<u32>,
    next_det: f64,
    /// looks left before the detector starts over: the device turned its frames
    turning: u8,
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
    /// someone is watching live
    pub live: bool,
    live_synced: bool,
    live_seq: u32,
    pub recordings: u32,
    /// "1280×720", once the encoder said
    pub video: String,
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
                sum += y[row * stride + x0..row * stride + x1].iter().map(|&v| u32::from(v)).sum::<u32>();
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

impl<O: Out> Rec<O> {
    pub fn new(home_id: &str, camera: &str, settings: CameraSettings, out: O) -> Self {
        let params = Params::default();
        Self {
            out,
            home_id: home_id.into(),
            camera: camera.into(),
            settings,
            power: Power::default(),
            encode: (settings.max_height, settings.fps),
            base: None,
            det: Detector::new(&params),
            grouper: Grouper::new(&params),
            next_det: 0.0,
            turning: 0,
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
            live: false,
            live_synced: false,
            live_seq: 0,
            recordings: 0,
            video: String::new(),
        }
    }

    /// A recording the device was recording when it died (what [`Out::open`] last kept): closed
    /// where its chunks end.
    pub fn recover(&mut self, saved: Option<Recording>) {
        if let Some(mut p) = saved.filter(|p| p.home_id == self.home_id && p.camera == self.camera && p.open) {
            (p.open, p.rev) = (false, p.rev + 1);
            self.record(&p);
        }
        self.out.open(None);
    }

    pub fn eff(&self) -> CameraSettings {
        effective(self.settings, self.power)
    }

    pub const fn is_recording(&self) -> bool {
        self.open.is_some()
    }

    /// Seconds since the first frame.
    fn secs(&mut self, t_us: i64) -> f64 {
        let now = self.out.now_ms();
        let (b, _) = *self.base.get_or_insert((t_us, now));
        (t_us - b) as f64 / 1e6
    }

    fn utc(&self, t: f64) -> Ms {
        self.base.map_or(0, |(_, u)| u) + (t * 1000.0).round() as Ms
    }

    fn utc_us(&self, us: i64) -> Ms {
        self.base.map_or(0, |(_, u)| u) + us / 1000
    }

    fn piece(&self, kind: Kind, t0: Ms, t1: Ms, recording: Option<&str>, seq: u32, bytes: &[u8]) -> Piece {
        Piece::new(&self.home_id, &self.camera, kind, t0, t1, recording, seq, bytes)
    }

    fn record(&mut self, rec: &Recording) {
        let json = serde_json::to_vec(rec).expect("records serialize");
        let p = self.piece(Kind::Recording, rec.start, rec.end, Some(&rec.id), rec.rev, &json);
        self.out.put(&p, &json);
    }

    /// Stop recording: a recording still open is finished now.
    pub fn stop(&mut self) {
        // finished as the grouper sees it now: movement (to its last moving frame), light, or nothing
        let closed = self.grouper.flush();
        self.close_recording(closed.as_ref());
    }

    /// An H.264 encoder's codec config (SPS and PPS, Annex B) for `w`×`h`: a new encoder
    /// starts. False if it is not usable.
    pub fn config(&mut self, config: &[u8], w: u32, h: u32) -> bool {
        let Some(avcc) = avcc(config) else { return false };
        self.set_track(Track { codec: Codec::Avc { avcc }, width: w as u16, height: h as u16 });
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
            self.gop(Gop { t0: samples[0].time, t1: time, samples });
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
                self.out.put(&p, &bytes);
            }
        }
        let bytes = g.fragment(seq);
        let p = self.piece(Kind::Chunk, t0, t1, Some(&id), seq, &bytes);
        if let Some(o) = &mut self.open {
            o.chunks.push(p.clone());
            o.rec.end = o.rec.end.max(t1);
        }
        let rec = self.open.as_ref().map(|o| o.rec.clone());
        self.out.open(rec.as_ref());
        self.out.put(&p, &bytes);
    }

    fn open_recording(&mut self, t: f64) {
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
        self.open = Some(Open { rec, seq: 0, chunks: vec![] });
        let from = ((t - f64::from(self.settings.pre_roll_s)) * 1e6) as i64;
        let ring: Vec<Gop> = self.ring.drain(..).filter(|g| g.t1 > from).collect();
        for g in &ring {
            self.write_chunk(g);
        }
    }

    /// The grouper closed the recording: `None` if it was nothing.
    fn close_recording(&mut self, closed: Option<&Closed<u32>>) {
        let Some(open) = self.open.take() else { return };
        self.out.open(None);
        let peaks = std::mem::take(&mut self.peaks);
        let mut rec = match closed {
            Some(c) => recording_of(&self.home_id, &self.camera, c, |t| self.utc(t)),
            None => Recording { kind: "none".into(), ..open.rec.clone() },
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

    /// The picture changes all at once, not the room: the device turned its frames (they follow
    /// its screen), or the camera opened again (its exposure settles). The detector skips 1.5 s
    /// of looks, then starts over from the picture then.
    pub const fn turned(&mut self) {
        self.turning = 4;
    }

    /// Is it time to look at a frame (twice a second)? Lets a device skip making gray frames.
    pub fn wants_gray(&self, t_us: i64) -> bool {
        match self.base {
            Some((b, _)) => (t_us - b) as f64 / 1e6 >= self.next_det,
            None => true,
        }
    }

    /// A gray frame (the Y plane, or already `detect::W`×`detect::H`) at `t_us`: looked at twice
    /// a second. Returns the JPEGs wanted of this very frame (answer each with [`Rec::jpeg`]).
    pub fn gray(&mut self, t_us: i64, y: &[u8], w: usize, h: usize, stride: usize) -> Vec<Want> {
        let t = self.secs(t_us);
        if t < self.next_det {
            return vec![];
        }
        self.next_det = t + 0.5;
        if self.turning > 0 {
            self.turning -= 1;
            if self.turning > 0 {
                return vec![];
            }
            self.det = Detector::new(&Params::default());
        }
        let f = if w == detect::W && h == detect::H && stride == w { self.det.push(y) } else { self.det.push(&shrink(y, w, h, stride)) };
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
            asks.push(Want { id: self.ask(Ask::Peak(pid, t)), still: false });
        }
        // a recording that reached its longest closes and the next opens in the same step
        if was && (closed.is_some() || !self.grouper.is_open()) {
            self.close_recording(closed.as_ref());
        }
        if self.grouper.is_open() && self.open.is_none() {
            self.open_recording(t);
        }
        if self.open.is_none() {
            let e = self.eff();
            self.encode = (e.max_height, e.fps);
        }
        if let Between::Pictures { every_s } = self.settings.between {
            if t - self.last_still >= f64::from(every_s) {
                self.last_still = t;
                let at = self.utc(t);
                asks.push(Want { id: self.ask(Ask::Still(at)), still: true });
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
                self.out.put(&p, &jpeg);
            }
            None => {}
        }
    }

    /// Live video for viewers: the init segment, then one fragment per frame from a keyframe on.
    fn send_live(&mut self, data: &[u8], time: i64, key: bool) {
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
        let frag = media::fragment(self.live_seq, &[Sample { data, time, duration: dur, key }]);
        send(&mut self.out, &frag, false, key);
    }

    /// Start or stop sending live video.
    pub const fn set_live(&mut self, on: bool) {
        self.live = on;
        self.live_synced = false;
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
        rec.boxes = peak.boxes.iter().map(detect::box_fraction).map(|[x, y, w, h]| [x as f32, y as f32, (x + w) as f32, (y + h) as f32]).collect();
    }
    rec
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

    /// Pieces kept in memory.
    #[derive(Default)]
    struct Mem {
        pieces: Vec<(Piece, Vec<u8>)>,
        removed: usize,
        open: Option<Recording>,
    }

    impl Out for Mem {
        fn put(&mut self, p: &Piece, bytes: &[u8]) {
            self.pieces.push((p.clone(), bytes.to_vec()));
        }
        fn remove(&mut self, p: &Piece) {
            self.pieces.retain(|(x, _)| x.hash != p.hash);
            self.removed += 1;
        }
        fn open(&mut self, rec: Option<&Recording>) {
            self.open = rec.cloned();
        }
        fn live(&mut self, _: Vec<u8>) {}
        fn live_backlog(&self) -> usize {
            0
        }
        fn now_ms(&self) -> Ms {
            1_800_000_000_000
        }
    }

    /// A textured room; a bright square crosses it from 20 s to 28 s.
    fn frame(t: f64) -> Vec<u8> {
        let (w, h) = (detect::W, detect::H);
        let mut f: Vec<u8> = (0..w * h).map(|i| ((i % w) * 7 + (i / w) * 13 + (i * 31 % 17)) as u8 / 2 + 40).collect();
        if (20.0..28.0).contains(&t) {
            let x0 = ((t - 20.0) * 30.0) as usize;
            for y in 60..120 {
                for x in x0..(x0 + 60).min(w) {
                    f[y * w + x] = 250;
                }
            }
        }
        f
    }

    #[test]
    fn a_crossing_makes_one_recording_with_video_and_a_picture() {
        let settings = CameraSettings { between: Between::Nothing, ..Default::default() };
        let mut r = Rec::new("home", "k-1", settings, Mem::default());
        r.set_track(Track { codec: Codec::Avc { avcc: vec![1, 0x64, 0, 0x1f, 0xff, 0xe1, 0, 0, 1, 0, 0] }, width: 640, height: 360 });
        let fps = 10;
        for n in 0..(60 * fps) {
            let t_us = i64::from(n) * 1_000_000 / i64::from(fps);
            let t = t_us as f64 / 1e6;
            for want in r.gray(t_us, &frame(t), detect::W, detect::H, detect::W) {
                r.jpeg(want.id, b"jpeg".to_vec());
            }
            r.sample(t_us, vec![0, 0, 0, 1, 0x65], n % (2 * fps) == 0);
        }
        let kinds = |k: Kind| r.out.pieces.iter().filter(|(p, _)| p.kind == k).count();
        let records: Vec<Recording> = r.out.pieces.iter().filter(|(p, _)| p.kind == Kind::Recording).map(|(_, b)| serde_json::from_slice(b).unwrap()).collect();
        let last = records.last().expect("a recording record");
        assert_eq!(records.len(), 2, "an open record, then the closed one");
        assert!(!last.open && last.kind == "motion" && last.picture.is_some());
        assert_eq!(kinds(Kind::Init), 1);
        assert_eq!(kinds(Kind::Picture), 1);
        // pre-roll (10 s) + 8 s of movement + post-roll (5 s), in 2 s chunks, give or take one
        let chunks = kinds(Kind::Chunk);
        assert!((10..=14).contains(&chunks), "{chunks} chunks");
        assert!(r.out.open.is_none());
        assert_eq!(r.recordings, 1);
    }

    #[test]
    fn a_video_keeps_the_shape_it_opened_with() {
        let settings = CameraSettings { between: Between::Nothing, ..Default::default() };
        let mut r = Rec::new("home", "k-1", settings, Mem::default());
        let avcc = vec![1, 0x64, 0, 0x1f, 0xff, 0xe1, 0, 0, 1, 0, 0];
        r.set_track(Track { codec: Codec::Avc { avcc: avcc.clone() }, width: 640, height: 360 });
        for n in 0..(60 * 2) {
            let t_us = i64::from(n) * 500_000;
            if n == 50 {
                // a new encoder in the middle of the movement (20 s to 28 s)
                r.set_track(Track { codec: Codec::Avc { avcc: avcc.clone() }, width: 360, height: 640 });
            }
            for want in r.gray(t_us, &frame(t_us as f64 / 1e6), detect::W, detect::H, detect::W) {
                r.jpeg(want.id, b"jpeg".to_vec());
            }
        }
        let last: Recording = r.out.pieces.iter().rev().find(|(p, _)| p.kind == Kind::Recording).map(|(_, b)| serde_json::from_slice(b).unwrap()).unwrap();
        assert!(!last.open && (last.width, last.height) == (640, 360), "{last:?}");
    }

    #[test]
    fn stopping_mid_movement_finishes_the_recording_as_movement() {
        let settings = CameraSettings { between: Between::Nothing, ..Default::default() };
        let mut r = Rec::new("home", "k-1", settings, Mem::default());
        for n in 0..(25 * 2) {
            let t_us = i64::from(n) * 500_000;
            for want in r.gray(t_us, &frame(t_us as f64 / 1e6), detect::W, detect::H, detect::W) {
                r.jpeg(want.id, b"jpeg".to_vec());
            }
        }
        assert!(r.is_recording());
        r.stop();
        let last: Recording = r.out.pieces.iter().rev().find(|(p, _)| p.kind == Kind::Recording).map(|(_, b)| serde_json::from_slice(b).unwrap()).unwrap();
        assert!(!last.open && last.kind == "motion" && last.end > last.start, "{last:?}");
        assert!(r.out.open.is_none() && !r.is_recording());
    }

    #[test]
    fn turning_the_device_is_not_movement() {
        let (w, h) = (detect::W, detect::H);
        let side = frame(0.0);
        // the same room standing (tall frames, turned a quarter), and on its other side
        let standing: Vec<u8> = (0..w * h).map(|i| side[(i % h) * w + (w - 1 - i / h)]).collect();
        let other_side: Vec<u8> = side.iter().rev().copied().collect();
        for (turned, tall) in [(&standing, true), (&other_side, false)] {
            for tell in [true, false] {
                let settings = CameraSettings { between: Between::Nothing, ..Default::default() };
                let mut r = Rec::new("home", "k-1", settings, Mem::default());
                let mut opened = false;
                for n in 0..(40 * 2) {
                    let t_us = i64::from(n) * 500_000;
                    if n == 20 && tell {
                        r.turned();
                    }
                    let asks = match (n < 20 || (n == 20 && tell), tall) {
                        (true, _) => r.gray(t_us, &side, w, h, w),
                        (false, true) => r.gray(t_us, turned, h, w, h),
                        (false, false) => r.gray(t_us, turned, w, h, w),
                    };
                    opened |= !asks.is_empty() || r.is_recording();
                }
                // told, no recording; untold, the test itself would see none
                assert_eq!(opened, !tell, "tall {tall}, told {tell}");
            }
        }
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
