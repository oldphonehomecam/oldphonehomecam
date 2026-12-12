//! Camera mode: this device records periods with movement at full quality, with pre- and
//! post-roll, plus a still a minute, into its outbox, and uploads them to the home's agent.
//!
//! The encoder runs all the time (a keyframe every 2 s, one GOP per chunk piece); the last
//! GOPs wait in memory as the pre-roll. The detector looks at 2 frames a second. When something
//! changes, a period opens: an open record goes out, then the pre-roll and every GOP after it,
//! as they are made (a page that dies mid-period keeps what it sent). The grouper decides when
//! the period closes (15 s after the last change): the closed record then says where the clip
//! ends, and stores drop the chunks past it (all of them if it was nothing, or light).
//!
//! Frames come from a track processor where the browser has one (it keeps running in a hidden
//! tab, where timers slow down), else from the video element on a timer.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, VecDeque};
use std::rc::Rc;

use detect::{Closed, Detector, Grouper, Params};
use futures::channel::mpsc::{unbounded, UnboundedSender};
use futures::future::{select, Either};
use futures::StreamExt;
use leptos::prelude::*;
use media::{Codec, Sample, Track};
use proto::{Between, CameraSettings, Kind, Msg, Ms, Period, Piece, Power, Role};
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{EncodedVideoChunk, EncodedVideoChunkType, HtmlVideoElement, MediaStreamTrack, OffscreenCanvas, OffscreenCanvasRenderingContext2d, VideoEncoder, VideoEncoderConfig, VideoFrame};

use crate::key::{self, DeviceKey};
use crate::net::{In, Link};
use crate::outbox::{Entry, Outbox};
use crate::util::{self, mono, msg, sleep, wait, wait_any, Interval, Res};

/// What the page shows.
#[derive(Clone, Copy)]
pub struct Status {
    pub state: RwSignal<String>,
    pub link: RwSignal<String>,
    /// pieces waiting, bytes
    pub outbox: RwSignal<(usize, u64)>,
    pub recording: RwSignal<bool>,
    pub live: RwSignal<bool>,
    pub video: RwSignal<String>,
    pub periods: RwSignal<u32>,
    /// the camera stopped by itself (its state says why): the page lets go of it
    pub failed: RwSignal<bool>,
    pub power: RwSignal<Power>,
}

impl Status {
    pub fn new() -> Status {
        Status {
            state: RwSignal::new(String::new()),
            link: RwSignal::new(String::new()),
            outbox: RwSignal::new((0, 0)),
            recording: RwSignal::new(false),
            live: RwSignal::new(false),
            video: RwSignal::new(String::new()),
            periods: RwSignal::new(0),
            failed: RwSignal::new(false),
            power: RwSignal::new(Power::default()),
        }
    }

    /// Back to "not running" (the state line is left to the caller).
    pub fn reset(&self) {
        self.link.set(String::new());
        self.recording.set(false);
        self.live.set(false);
        self.video.set(String::new());
        self.periods.set(0);
        self.failed.set(false);
        self.power.set(Power::default());
    }
}

struct Smp {
    data: Vec<u8>,
    time: i64,
    key: bool,
}

/// One keyframe and the frames up to the next.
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

/// The period being recorded: its open record (its end follows the chunks sent), and the
/// chunks sent so far.
struct Open {
    rec: Period,
    seq: u32,
    chunks: Vec<Piece>,
}

/// Where an open period is remembered, to finish it if the page dies.
const OPEN_KEY: &str = "hc_open";

enum Job {
    Put(Piece, Vec<u8>),
    Remove(Entry),
}

struct Enc {
    enc: VideoEncoder,
    codec: String,
    width: u32,
    height: u32,
    _cbs: (Closure<dyn FnMut(JsValue, JsValue)>, Closure<dyn FnMut(JsValue)>),
}

struct State {
    site: String,
    camera: String,
    settings: CameraSettings,
    /// codec families every viewer of the site can decode
    viewers: Vec<String>,
    video: HtmlVideoElement,
    /// mono() at start, and the UTC ms it corresponds to
    t0: f64,
    utc0: Ms,
    det: Detector,
    grouper: Grouper<u32>,
    next_frame: f64,
    next_det: f64,
    /// mono() of the last frame from the camera
    last_frame: f64,
    frames: u64,
    enc: Option<Enc>,
    reconfigure: bool,
    track: Option<Track>,
    init: Option<Vec<u8>>,
    cur: Vec<Smp>,
    ring: VecDeque<Gop>,
    open: Option<Open>,
    peaks: HashMap<u32, (f64, Vec<u8>)>,
    next_peak: u32,
    last_still: f64,
    link: Option<Rc<Link>>,
    live: bool,
    live_synced: bool,
    live_seq: u32,
    stopped: bool,
    /// battery and heat; `saver` lowers the quality
    power: Power,
    jobs: UnboundedSender<Job>,
    status: Status,
}

type Shared = Rc<RefCell<State>>;

/// Quality while saving power: on battery, or hot.
const SAVER_HEIGHT: u32 = 720;
const SAVER_FPS: u32 = 10;

impl State {
    /// The settings in use: the owner's, lowered while saving power.
    fn eff(&self) -> CameraSettings {
        let mut s = self.settings;
        if self.power.saver {
            s.max_height = s.max_height.min(SAVER_HEIGHT);
            s.fps = s.fps.min(SAVER_FPS);
        }
        s
    }

    /// Start the encoder again for new settings: now, or when the open period closes.
    fn reencode(&mut self, me: &Shared) {
        if self.open.is_some() {
            self.reconfigure = true;
        } else {
            start_encoder(me);
        }
    }

    /// New battery or heat readings: lower or restore the quality, and tell the agent.
    fn set_power(&mut self, p: Power, me: &Shared) {
        if p == self.power {
            return;
        }
        let saver_changed = p.saver != self.power.saver;
        self.power = p;
        self.status.power.set(p);
        if let Some(l) = &self.link {
            let _ = l.send(&Msg::Power(p));
        }
        if saver_changed {
            self.reencode(me);
        }
    }

    fn utc(&self, t: f64) -> Ms {
        self.utc0 + (t * 1000.0).round() as Ms
    }

    fn utc_us(&self, us: i64) -> Ms {
        self.utc0 + us / 1000
    }

    fn put(&self, p: Piece, bytes: Vec<u8>) {
        let _ = self.jobs.unbounded_send(Job::Put(p, bytes));
    }

    fn piece(&self, kind: Kind, t0: Ms, t1: Ms, period: Option<&str>, seq: u32, bytes: &[u8]) -> Piece {
        Piece::new(&self.site, &self.camera, kind, t0, t1, period, seq, bytes)
    }

    fn record(&self, rec: &Period) {
        let json = serde_json::to_vec(rec).expect("records serialize");
        let p = self.piece(Kind::Period, rec.start, rec.end, Some(&rec.id), rec.rev, &json);
        self.put(p, json);
    }

    /// Stop by itself: the page shows `why` and lets go of the camera.
    fn fail(&mut self, why: &str) {
        if self.stopped {
            return;
        }
        self.stop();
        self.status.state.set(why.into());
        self.status.failed.set(true);
    }

    /// Stop recording: a period still open ends where its chunks do.
    fn stop(&mut self) {
        self.stopped = true;
        self.link = None;
        if let Some(o) = self.open.take() {
            let rec = Period { open: false, rev: o.rec.rev + 1, ..o.rec };
            self.record(&rec);
            util::local_set(OPEN_KEY, "");
            self.status.recording.set(false);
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
                self.put(p, bytes);
            }
        }
        let bytes = g.fragment(seq);
        let p = self.piece(Kind::Chunk, t0, t1, Some(&id), seq, &bytes);
        if let Some(o) = &mut self.open {
            o.chunks.push(p.clone());
            o.rec.end = o.rec.end.max(t1);
            util::local_set(OPEN_KEY, &serde_json::to_string(&o.rec).unwrap_or_default());
        }
        self.put(p, bytes);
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
        util::local_set(OPEN_KEY, &serde_json::to_string(&rec).unwrap_or_default());
        self.open = Some(Open { rec, seq: 0, chunks: vec![] });
        self.status.recording.set(true);
        let from = ((t - self.settings.pre_roll_s as f64) * 1e6) as i64;
        let ring: Vec<Gop> = self.ring.drain(..).filter(|g| g.t1 > from).collect();
        for g in &ring {
            self.write_chunk(g);
        }
    }

    /// The grouper closed the period: `None` if it was nothing.
    fn close_period(&mut self, closed: Option<Closed<u32>>) {
        let Some(open) = self.open.take() else { return };
        util::local_set(OPEN_KEY, "");
        self.status.recording.set(false);
        let peaks = std::mem::take(&mut self.peaks);
        let mut rec = match &closed {
            Some(c) => Period::from_closed(&self.site, &self.camera, c, |t| self.utc(t)),
            None => Period { kind: "none".into(), ..open.rec.clone() },
        };
        rec.id = open.rec.id.clone(); // the same start, computed once
        (rec.open, rec.rev) = (false, open.rec.rev + 1);
        // the clip ends with the post-roll; light changes and nothing keep no clip
        let keep = match &closed {
            Some(Closed::Motion(p)) => self.utc(p.end + self.settings.post_roll_s as f64),
            _ => 0,
        };
        rec.clip_end = Some(keep);
        for c in open.chunks.iter().filter(|c| c.t0 > keep) {
            let _ = self.jobs.unbounded_send(Job::Remove(Entry { piece: c.clone(), folder: None }));
        }
        if let Some(Closed::Motion(p)) = &closed {
            if let Some((t, jpeg)) = p.peak.as_ref().and_then(|k| peaks.get(&k.at)) {
                let at = self.utc(*t);
                let pic = self.piece(Kind::Picture, at, at, Some(&rec.id), 0, jpeg);
                rec.picture = Some(pic.hash.clone());
                self.put(pic, jpeg.clone());
            }
            if let Some(t) = &self.track {
                (rec.codec, rec.width, rec.height) = (Some(t.codec_string()), t.width as u32, t.height as u32);
            }
            self.status.periods.update(|n| *n += 1);
        }
        self.record(&rec);
    }

    /// An encoded frame.
    fn chunk(&mut self, chunk: EncodedVideoChunk, meta: JsValue) {
        let mut data = vec![0u8; chunk.byte_length() as usize];
        if chunk.copy_to_with_u8_slice(&mut data).is_err() {
            return;
        }
        let time = chunk.timestamp() as i64;
        let key = chunk.type_() == EncodedVideoChunkType::Key;
        let config = util::get(&meta, "decoderConfig");
        if !config.is_undefined() {
            self.new_track(&config);
        }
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

    fn new_track(&mut self, config: &JsValue) {
        let Some(e) = &self.enc else { return };
        let desc = util::get(config, "description");
        let desc = (!desc.is_undefined()).then(|| util::bytes(&desc));
        let codec = match e.codec.get(..4) {
            Some("avc1") => match desc {
                Some(avcc) => Codec::Avc { avcc },
                None => return,
            },
            Some("vp09") => Codec::Vp9 { codec: e.codec.clone() },
            _ => Codec::Av1 { codec: e.codec.clone(), av1c: desc },
        };
        let track = Track { codec, width: e.width as u16, height: e.height as u16 };
        if self.track.as_ref() != Some(&track) {
            self.init = Some(media::init_segment(&track));
            self.status.video.set(format!("{}×{}", track.width, track.height));
            self.track = Some(track);
            self.live_synced = false;
        }
    }

    /// Live video for watchers: the init segment, then one fragment per frame from a keyframe on.
    fn send_live(&mut self, data: &[u8], time: i64, key: bool) {
        let Some(link) = &self.link else { return };
        if link.buffered() > 2 << 20 {
            self.live_synced = false; // congested: drop until the next keyframe
            return;
        }
        let send = |bytes: &[u8], init: bool, key: bool| {
            for f in proto::live_frames(&self.site, &self.camera, bytes, init, key, Some(time)) {
                let _ = link.send_bin_now(&f);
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

    /// Detector, period grouping, stills: twice a second.
    fn look(&mut self, t: f64, frame: &VideoFrame, ctx: &OffscreenCanvasRenderingContext2d, me: &Shared) {
        if ctx.draw_image_with_video_frame_and_dw_and_dh(frame, 0.0, 0.0, detect::W as f64, detect::H as f64).is_err() {
            return;
        }
        let Ok(img) = ctx.get_image_data(0, 0, detect::W as i32, detect::H as i32) else { return };
        let px = img.data();
        let gray: Vec<u8> = px.chunks_exact(4).map(|p| ((77 * p[0] as u32 + 150 * p[1] as u32 + 29 * p[2] as u32 + 128) >> 8) as u8).collect();
        let f = self.det.push(&gray);
        let was = self.grouper.is_open();
        let pid = self.next_peak;
        let became_peak = Cell::new(false);
        let closed = self.grouper.push(t, f, || {
            became_peak.set(true);
            pid
        });
        if became_peak.get() {
            self.next_peak += 1;
            capture(me, frame, 1920, 0.85, move |st, jpeg| {
                st.peaks.insert(pid, (t, jpeg));
            });
        }
        // a period that reached its longest closes and the next opens in the same step
        if was && (closed.is_some() || !self.grouper.is_open()) {
            self.close_period(closed);
        }
        if self.grouper.is_open() && self.open.is_none() {
            self.open_period(t);
        }
        if self.reconfigure && self.open.is_none() {
            self.reconfigure = false;
            start_encoder(me);
        }
        if let Between::Pictures { every_s } = self.settings.between {
            if t - self.last_still >= every_s as f64 {
                self.last_still = t;
                let at = self.utc(t);
                capture(me, frame, 1280, 0.7, move |st, jpeg| {
                    let p = st.piece(Kind::Still, at, at, None, 0, &jpeg);
                    st.put(p, jpeg);
                });
            }
        }
    }
}

/// A JPEG of `frame`, at most `max_w` wide: drawn now, encoded later; `then` stores it.
fn capture(me: &Shared, frame: &VideoFrame, max_w: u32, q: f64, then: impl FnOnce(&mut State, Vec<u8>) + 'static) {
    let (vw, vh) = (frame.display_width().max(1), frame.display_height().max(1));
    let w = vw.min(max_w);
    let h = (vh as f64 * w as f64 / vw as f64).round() as u32;
    let drawn = (|| -> Res<OffscreenCanvas> {
        let c = OffscreenCanvas::new(w, h).map_err(msg)?;
        let ctx: OffscreenCanvasRenderingContext2d = c.get_context("2d").map_err(msg)?.ok_or("no 2d context")?.unchecked_into();
        ctx.draw_image_with_video_frame_and_dw_and_dh(frame, 0.0, 0.0, w as f64, h as f64).map_err(msg)?;
        Ok(c)
    })();
    let me = me.clone();
    wasm_bindgen_futures::spawn_local(async move {
        let r = async {
            let c = drawn?;
            let o = web_sys::ImageEncodeOptions::new();
            o.set_type("image/jpeg");
            o.set_quality(q);
            let blob: web_sys::Blob = wait(c.convert_to_blob_with_options(&o).map_err(msg)?).await?;
            Ok::<_, String>(util::bytes(&wait_any(blob.array_buffer()).await?))
        };
        match r.await {
            Ok(b) => then(&mut me.borrow_mut(), b),
            Err(e) => web_sys::console::warn_1(&format!("picture: {e}").into()),
        }
    });
}

/// One frame from the camera: encoded at the set rate, looked at twice a second.
fn on_frame(me: &Shared, frame: VideoFrame, ctx: &OffscreenCanvasRenderingContext2d) {
    let mut st = me.borrow_mut();
    st.last_frame = mono();
    let t = mono() - st.t0;
    let fps = st.eff().fps.clamp(1, 30);
    let step = 1.0 / fps as f64;
    if st.stopped || t < st.next_frame - 0.005 {
        frame.close();
        return;
    }
    st.next_frame = if st.next_frame + step < t { t + step } else { st.next_frame + step };
    let key_every = (fps * 2) as u64;
    if let Some(e) = &st.enc {
        if e.enc.state() == web_sys::CodecState::Configured && e.enc.encode_queue_size() <= 3 {
            let init = web_sys::VideoFrameInit::new();
            // web-sys declares this an i32 (35 minutes of microseconds); it is a 64-bit number
            util::set(&init, "timestamp", (t * 1e6).round());
            if let Ok(copy) = VideoFrame::new_with_video_frame_and_video_frame_init(&frame, &init) {
                let o = web_sys::VideoEncoderEncodeOptions::new();
                o.set_key_frame(st.frames % key_every == 0);
                if e.enc.encode_with_options(&copy, &o).is_ok() {
                    st.frames += 1;
                }
                copy.close();
            }
        }
    }
    if t >= st.next_det {
        st.next_det = t + 0.5;
        st.look(t, &frame, ctx, me);
    }
    frame.close();
}

/// Feed the camera's frames to [`on_frame`]: from a track processor (true), or nothing (false:
/// the caller uses a timer).
fn read_frames(me: &Shared, track: &MediaStreamTrack, ctx: OffscreenCanvasRenderingContext2d) -> bool {
    if !js_sys::Reflect::has(&util::window(), &"MediaStreamTrackProcessor".into()).unwrap_or(false) {
        return false;
    }
    let Ok(p) = web_sys::MediaStreamTrackProcessor::new(&web_sys::MediaStreamTrackProcessorInit::new(track)) else { return false };
    let reader: web_sys::ReadableStreamDefaultReader = p.readable().get_reader().unchecked_into();
    let me = me.clone();
    wasm_bindgen_futures::spawn_local(async move {
        while let Ok(r) = wait_any(reader.read()).await {
            if util::get(&r, "done").as_bool() == Some(true) {
                break;
            }
            let frame: VideoFrame = util::get(&r, "value").unchecked_into();
            if me.borrow().stopped {
                frame.close();
                let _ = reader.cancel();
                break;
            }
            on_frame(&me, frame, &ctx);
        }
    });
    true
}

/// Codec strings by family, for the resolution.
fn codec_for(family: &str, height: u32) -> String {
    match family {
        "av01" => "av01.0.08M.08".into(),
        "vp09" => "vp09.00.40.08".into(),
        _ if height > 720 => "avc1.640028".into(),
        _ => "avc1.64001f".into(),
    }
}

fn encoder_config(codec: &str, w: u32, h: u32, fps: u32) -> VideoEncoderConfig {
    let c = VideoEncoderConfig::new(codec, h, w);
    let base = if h > 720 { 4e6 } else if h > 480 { 2.5e6 } else { 1.2e6 };
    // VP9 and AV1 reach the same quality with less
    c.set_bitrate(if codec.starts_with("avc1") { base } else { base * 0.6 } as u32);
    c.set_framerate(fps as f64);
    c.set_bitrate_mode(web_sys::VideoEncoderBitrateMode::Variable);
    c.set_latency_mode(web_sys::LatencyMode::Quality);
    // H.264 comes as AVC (length-prefixed, avcC in decoderConfig.description): WebCodecs' default
    c
}

async fn supported(c: &VideoEncoderConfig) -> bool {
    match wait::<web_sys::VideoEncoderSupport>(VideoEncoder::is_config_supported(c)).await {
        Ok(s) => s.get_supported().unwrap_or(false),
        Err(_) => false,
    }
}

/// Codec families this browser encodes at this size.
pub async fn encodable(w: u32, h: u32) -> Vec<String> {
    let mut out = vec![];
    for fam in ["avc1", "vp09", "av01"] {
        if supported(&encoder_config(&codec_for(fam, h), w, h, 15)).await {
            out.push(fam.to_string());
        }
    }
    out
}

/// The encoder size for this video under `max_height` (even numbers).
fn target_size(vw: u32, vh: u32, max_h: u32) -> (u32, u32) {
    let h = vh.min(max_h.max(240));
    let w = (vw as f64 * h as f64 / vh.max(1) as f64).round() as u32;
    (w & !1, h & !1)
}

/// (Re)start the encoder for the current settings and the viewers' codecs: AV1 or VP9 when
/// every viewer decodes it and this device encodes it in hardware, else H.264.
fn start_encoder(me: &Shared) {
    let me = me.clone();
    wasm_bindgen_futures::spawn_local(async move {
        let (max_h, fps, viewers, video) = {
            let st = me.borrow();
            let s = st.eff();
            (s.max_height, s.fps.clamp(1, 30), st.viewers.clone(), st.video.clone())
        };
        let (w, h) = target_size(video.video_width(), video.video_height(), max_h);
        let mut codec = codec_for("avc1", h);
        for fam in ["av01", "vp09"] {
            if !viewers.iter().any(|v| v == fam) {
                continue;
            }
            let c = encoder_config(&codec_for(fam, h), w, h, fps);
            c.set_hardware_acceleration(web_sys::HardwareAcceleration::PreferHardware);
            if supported(&c).await {
                codec = codec_for(fam, h);
                break;
            }
        }
        let cfg = encoder_config(&codec, w, h, fps);
        let m = me.clone();
        let on_out = Closure::<dyn FnMut(JsValue, JsValue)>::new(move |chunk: JsValue, meta: JsValue| {
            m.borrow_mut().chunk(chunk.unchecked_into(), meta);
        });
        let m = me.clone();
        let on_err = Closure::<dyn FnMut(JsValue)>::new(move |e: JsValue| m.borrow_mut().fail(&format!("stopped: the video encoder failed ({})", msg(e))));
        let init = web_sys::VideoEncoderInit::new(on_err.as_ref().unchecked_ref(), on_out.as_ref().unchecked_ref());
        let s = me.borrow().status;
        let enc = match VideoEncoder::new(&init) {
            Ok(e) => e,
            Err(e) => return s.state.set(format!("no video encoder: {}", msg(e))),
        };
        if let Err(e) = enc.configure(&cfg) {
            return s.state.set(format!("the encoder refused {w}×{h}: {}", msg(e)));
        }
        let mut st = me.borrow_mut();
        if st.stopped {
            let _ = enc.close();
            return;
        }
        if let Some(old) = st.enc.take() {
            let _ = old.enc.close();
        }
        st.cur.clear();
        st.ring.clear();
        st.track = None;
        st.frames = 0;
        st.enc = Some(Enc { enc, codec, width: w, height: h, _cbs: (on_out, on_err) });
    });
}

/// Writes outbox jobs one after another.
async fn writer(outbox: Outbox, mut jobs: futures::channel::mpsc::UnboundedReceiver<Job>, status: Status) {
    while let Some(j) = jobs.next().await {
        match j {
            Job::Put(p, bytes) => {
                if let Err(e) = outbox.put(&p, &bytes).await {
                    status.state.set(format!("storage: {e}"));
                }
            }
            // may be sent already, and gone
            Job::Remove(e) => {
                let _ = outbox.remove(&e).await;
            }
        }
    }
}

/// Talks to the agent: hello and the key's proof, settings, sending what the outbox holds,
/// live requests. Ends when the camera stops.
async fn uploader(me: Shared, outbox: Outbox, name: String, key: DeviceKey) {
    let (site, camera, status, video) = {
        let st = me.borrow();
        (st.site.clone(), st.camera.clone(), st.status, st.video.clone())
    };
    let stopped = || me.borrow().stopped;
    let mut approving = false;
    while !stopped() {
        if let Ok((ready, total)) = outbox.ready().await {
            status.outbox.set((ready.len(), total));
        }
        if !approving {
            status.link.set("looking for the home's agent…".into());
        }
        let (link, mut inc) = match Link::home(&site).await {
            Ok(l) => l,
            Err(e) => {
                status.link.set(format!("not connected ({e}); recording into this device, retrying"));
                sleep(10_000).await;
                continue;
            }
        };
        let link = Rc::new(link);
        let codecs = encodable(video.video_width(), video.video_height()).await;
        let _ = link.send(&Msg::Hello { role: Role::Camera, version: 1, site: site.clone(), camera: Some(camera.clone()), name: Some(name.clone()), codecs, key: Some(key.public.clone()) });
        let mut inflight: HashMap<String, Entry> = HashMap::new();
        let (mut last_offer, mut last_progress, mut welcomed) = (f64::MIN, mono(), false);
        while !stopped() {
            if welcomed && inflight.is_empty() && mono() - last_offer > 2.0 {
                last_offer = mono();
                match outbox.ready().await {
                    Ok((ready, total)) => {
                        status.outbox.set((ready.len(), total));
                        let batch: Vec<Entry> = ready.into_iter().take(40).collect();
                        if !batch.is_empty() {
                            let pieces = batch.iter().map(|e| e.piece.clone()).collect();
                            inflight = batch.into_iter().map(|e| (e.piece.hash.clone(), e)).collect();
                            last_progress = mono();
                            let _ = link.send(&Msg::Have { pieces });
                        }
                    }
                    Err(e) => status.state.set(format!("storage: {e}")),
                }
            }
            if !inflight.is_empty() && mono() - last_progress > 60.0 {
                inflight.clear(); // the agent went quiet: offer again
            }
            let m = match select(Box::pin(inc.recv()), Box::pin(sleep(1000))).await {
                Either::Left((m, _)) => m,
                Either::Right(_) => continue,
            };
            match m {
                In::Text(Msg::Challenge { nonce }) => match key.sign(&nonce).await {
                    Ok(sig) => {
                        let _ = link.send(&Msg::Proof { sig });
                    }
                    Err(e) => {
                        status.link.set(format!("could not sign in to the agent: {e}"));
                        break;
                    }
                },
                In::Text(Msg::Welcome { site_name, settings, codecs, .. }) => {
                    (welcomed, approving) = (true, false);
                    status.link.set(format!("connected to {site_name}"));
                    let mut st = me.borrow_mut();
                    st.link = Some(link.clone());
                    if st.power != Power::default() {
                        let _ = link.send(&Msg::Power(st.power));
                    }
                    let s = settings.unwrap_or(st.settings);
                    let changed = s.max_height != st.settings.max_height || s.fps != st.settings.fps || codecs != st.viewers;
                    st.settings = s;
                    st.viewers = codecs;
                    util::local_set("hc_settings", &serde_json::to_string(&s).unwrap_or_default());
                    util::local_set("hc_viewers", &serde_json::to_string(&st.viewers).unwrap_or_default());
                    if changed {
                        st.reencode(&me);
                    }
                }
                In::Text(Msg::Want { hashes }) => {
                    last_progress = mono();
                    for h in hashes {
                        let Some(e) = inflight.get(&h) else { continue };
                        match outbox.read(e).await {
                            Ok(bytes) => {
                                for f in proto::piece_frames(&h, &bytes) {
                                    if link.send_bin(&f).await.is_err() {
                                        break;
                                    }
                                }
                            }
                            Err(_) => {
                                inflight.remove(&h);
                            }
                        }
                    }
                }
                In::Text(Msg::Ack { hashes }) => {
                    last_progress = mono();
                    for h in hashes {
                        if let Some(e) = inflight.remove(&h) {
                            let _ = outbox.remove(&e).await;
                            status.outbox.update(|o| {
                                o.0 = o.0.saturating_sub(1);
                                o.1 = o.1.saturating_sub(e.piece.size);
                            });
                        }
                    }
                }
                In::Text(Msg::Watch { on, .. }) => {
                    let mut st = me.borrow_mut();
                    st.live = on;
                    st.live_synced = false;
                    status.live.set(on);
                }
                In::Text(Msg::Replaced) => {
                    me.borrow_mut().fail("stopped: this camera was started again somewhere else");
                    break;
                }
                In::Text(Msg::Error { message }) => {
                    approving = message.contains("approve");
                    let wait = if approving {
                        status.link.set("waiting for the owner to approve this camera (on the watch page)".into());
                        5_000
                    } else {
                        status.link.set(format!("the agent refused: {message}"));
                        20_000
                    };
                    sleep(wait).await;
                    break;
                }
                In::Closed => break,
                _ => {}
            }
        }
        let mut st = me.borrow_mut();
        st.link = None;
        st.live = false;
        status.live.set(false);
    }
    status.link.set(String::new());
}

/// Hold this browser's camera lock (one camera page at a time: they would share one key).
/// `Ok(None)` if another tab has it; the function lets go of it.
async fn camera_lock() -> Res<Option<js_sys::Function>> {
    let locks = util::get(&util::window().navigator(), "locks");
    if locks.is_undefined() {
        return Ok(Some(js_sys::Function::new_no_args("")));
    }
    let (tx, rx) = futures::channel::oneshot::channel::<Option<js_sys::Function>>();
    let cb = Closure::once_into_js(move |lock: JsValue| -> JsValue {
        if lock.is_null() {
            let _ = tx.send(None);
            return JsValue::UNDEFINED;
        }
        let mut release = None;
        let held = js_sys::Promise::new(&mut |resolve, _| release = Some(resolve));
        let _ = tx.send(release);
        held.into()
    });
    let opts = js_sys::Object::new();
    util::set(&opts, "ifAvailable", true);
    let request: js_sys::Function = util::get(&locks, "request").unchecked_into();
    request.call3(&locks, &"homecam-camera".into(), &opts, &cb).map_err(msg)?;
    rx.await.map_err(|_| "the browser dropped the camera lock".to_string())
}

/// Ask for the screen to stay on (again: browsers let go of it when the page is hidden).
fn keep_screen_on(wake: &Rc<RefCell<Option<JsValue>>>) {
    let wake = wake.clone();
    wasm_bindgen_futures::spawn_local(async move {
        if let Ok(w) = wait_any(util::window().navigator().wake_lock().request(web_sys::WakeLockType::Screen)).await {
            *wake.borrow_mut() = Some(w);
        }
    });
}

/// Everything a running camera holds; dropping it stops the camera.
pub struct Running {
    _tick: Option<Interval>,
    _watchdog: Interval,
    _sensors: Sensors,
    stream: web_sys::MediaStream,
    me: Shared,
    wake: Rc<RefCell<Option<JsValue>>>,
    on_visible: Closure<dyn FnMut()>,
    _on_ended: Closure<dyn FnMut()>,
    release: js_sys::Function,
}

impl Drop for Running {
    fn drop(&mut self) {
        let mut st = self.me.borrow_mut();
        st.stop();
        if let Some(e) = st.enc.take() {
            let _ = e.enc.close();
        }
        drop(st);
        for t in self.stream.get_tracks() {
            let t: MediaStreamTrack = t.unchecked_into();
            t.set_onended(None);
            t.stop();
        }
        let _ = util::window().document().map(|d| d.remove_event_listener_with_callback("visibilitychange", self.on_visible.as_ref().unchecked_ref()));
        if let Some(w) = self.wake.borrow_mut().take() {
            if let Ok(f) = util::get(&w, "release").dyn_into::<js_sys::Function>() {
                let _ = f.call0(&w);
            }
        }
        let _ = self.release.call0(&JsValue::NULL);
    }
}

fn saved<T: serde::de::DeserializeOwned>(key: &str) -> Option<T> {
    serde_json::from_str(&util::local_get(key)?).ok()
}

/// The lens this device used last: "environment" (back, the default) or "user" (front).
pub fn facing() -> String {
    util::local_get("hc_facing").filter(|f| f == "user").unwrap_or_else(|| "environment".into())
}

/// Open this device's camera (`facing`: "environment" or "user") at the saved size and rate.
pub async fn open(facing: &str) -> Res<web_sys::MediaStream> {
    let settings: CameraSettings = saved("hc_settings").unwrap_or_default();
    let md = util::window().navigator().media_devices().map_err(msg)?;
    let c = web_sys::MediaStreamConstraints::new();
    let v = js_sys::Object::new();
    let ideal = |x: f64| {
        let o = js_sys::Object::new();
        util::set(&o, "ideal", x);
        o
    };
    util::set(&v, "height", ideal(settings.max_height as f64));
    util::set(&v, "width", ideal((settings.max_height as f64 * 16.0 / 9.0).round()));
    util::set(&v, "frameRate", ideal(settings.fps as f64));
    util::set(&v, "facingMode", ideal_str(facing));
    c.set_video(&v);
    c.set_audio(&JsValue::FALSE);
    wait(md.get_user_media_with_constraints(&c).map_err(msg)?).await
}

/// How many cameras this device has (names and count are known once one is open).
pub async fn camera_count() -> usize {
    let Ok(p) = util::window().navigator().media_devices().and_then(|m| m.enumerate_devices()) else { return 0 };
    let Ok(list) = wait::<js_sys::Array>(p).await else { return 0 };
    list.iter().filter(|d| util::get(d, "kind").as_string().as_deref() == Some("videoinput")).count()
}

/// Let go of a camera stream.
pub fn close(stream: &web_sys::MediaStream) {
    for t in stream.get_tracks() {
        t.unchecked_into::<MediaStreamTrack>().stop();
    }
}

/// Start recording `stream` (from [`open`]) on `video`. The camera's id comes from this
/// browser's camera key. The recording owns the stream: stopping it closes the stream.
pub async fn start(site: String, name: String, video: HtmlVideoElement, stream: web_sys::MediaStream, status: Status) -> Res<Running> {
    let release = camera_lock().await?.ok_or("this browser already runs a camera in another tab")?;
    // let go of the lock if anything below fails
    let mut guard = Release(Some(release.clone()));
    let key = key::device_key().await?;
    let settings: CameraSettings = saved("hc_settings").unwrap_or_default();
    let camera = key.id.clone();
    let nav = util::window().navigator();
    let track: MediaStreamTrack = stream.get_video_tracks().get(0).dyn_into().map_err(|_| "the camera gave no video")?;
    video.set_src_object(Some(&stream));
    video.set_muted(true);
    let _ = wait_any(video.play().map_err(msg)?).await;
    for _ in 0..50 {
        if video.video_width() > 0 {
            break;
        }
        sleep(100).await;
    }
    // keep recordings when the browser runs low on space, and the screen on
    let _ = wait_any(nav.storage().persist().map_err(msg)?).await;
    let wake = Rc::new(RefCell::new(None));
    keep_screen_on(&wake);

    let outbox = Outbox::open(&site, &camera).await?;
    let (jobs, rx) = unbounded();
    wasm_bindgen_futures::spawn_local(writer(outbox.clone(), rx, status));
    let params = Params::default();
    let me: Shared = Rc::new(RefCell::new(State {
        site: site.clone(),
        camera: camera.clone(),
        settings,
        viewers: saved("hc_viewers").unwrap_or_default(),
        video: video.clone(),
        t0: mono(),
        utc0: util::now_ms(),
        det: Detector::new(&params),
        grouper: Grouper::new(&params),
        next_frame: 0.0,
        next_det: 0.0,
        last_frame: mono(),
        frames: 0,
        enc: None,
        reconfigure: false,
        track: None,
        init: None,
        cur: vec![],
        ring: VecDeque::new(),
        open: None,
        peaks: HashMap::new(),
        next_peak: 0,
        last_still: f64::MIN,
        link: None,
        live: false,
        live_synced: false,
        live_seq: 0,
        stopped: false,
        power: Power::default(),
        jobs,
        status,
    }));
    // a period the page was recording when it died: closed where its chunks end
    if let Some(mut rec) = saved::<Period>(OPEN_KEY).filter(|r| r.site == site && r.camera == camera) {
        (rec.open, rec.rev) = (false, rec.rev + 1);
        me.borrow().record(&rec);
    }
    util::local_set(OPEN_KEY, "");
    start_encoder(&me);

    let canvas = OffscreenCanvas::new(detect::W as u32, detect::H as u32).map_err(msg)?;
    let opts = js_sys::Object::new();
    util::set(&opts, "willReadFrequently", true);
    let ctx: OffscreenCanvasRenderingContext2d = canvas.get_context_with_context_options("2d", &opts).map_err(msg)?.ok_or("no 2d context")?.unchecked_into();
    let processor = read_frames(&me, &track, ctx.clone());
    let tick = (!processor).then(|| {
        let (m, v) = (me.clone(), video.clone());
        Interval::new((1000 / settings.fps.clamp(1, 30)) as i32, move || {
            if v.ready_state() >= 2 {
                if let Ok(f) = VideoFrame::new_with_html_video_element(&v) {
                    on_frame(&m, f, &ctx);
                }
            }
        })
    });
    // a camera that goes away (unplugged, taken by another app) stops the page, loudly
    let m = me.clone();
    let on_ended = Closure::<dyn FnMut()>::new(move || m.borrow_mut().fail("stopped: the camera was disconnected"));
    track.set_onended(Some(on_ended.as_ref().unchecked_ref()));
    let m = me.clone();
    let watchdog = Interval::new(5_000, move || {
        // timers in a hidden tab are slowed down: only a track processor keeps time there
        let hidden = util::window().document().is_some_and(|d| d.hidden());
        let mut st = m.borrow_mut();
        if (processor || !hidden) && mono() - st.last_frame > 15.0 {
            st.fail("stopped: the camera sent no video for 15 s (is another app using it?)");
        }
    });
    let w = wake.clone();
    let on_visible = Closure::<dyn FnMut()>::new(move || {
        if util::window().document().is_some_and(|d| !d.hidden()) {
            keep_screen_on(&w);
        }
    });
    if let Some(d) = util::window().document() {
        let _ = d.add_event_listener_with_callback("visibilitychange", on_visible.as_ref().unchecked_ref());
    }
    let sensors = Sensors::start(&me);
    status.state.set("recording periods with movement".into());
    wasm_bindgen_futures::spawn_local(uploader(me.clone(), outbox, name, key));
    guard.0 = None;
    Ok(Running { _tick: tick, _watchdog: watchdog, _sensors: sensors, stream, me, wake, on_visible, _on_ended: on_ended, release })
}

/// Battery (where the browser tells: Chrome on Android) and heat (the Compute Pressure API,
/// where there is one), checked every 10 s. On battery or hot the camera saves power.
struct Sensors {
    _tick: Interval,
    pressure: Option<(JsValue, Closure<dyn FnMut(js_sys::Array)>)>,
}

impl Sensors {
    fn start(me: &Shared) -> Sensors {
        let battery: Rc<RefCell<Option<JsValue>>> = Rc::default();
        let hot = Rc::new(Cell::new(false));
        let check = {
            let (me, battery, hot) = (me.clone(), battery.clone(), hot.clone());
            Rc::new(move || {
                if me.borrow().stopped {
                    return;
                }
                let b = battery.borrow();
                let level = b.as_ref().and_then(|b| util::get(b, "level").as_f64()).map(|l| (l * 100.0).round().clamp(0.0, 100.0) as u8);
                let charging = b.as_ref().and_then(|b| util::get(b, "charging").as_bool());
                let p = Power { battery: level, charging, hot: hot.get(), saver: charging == Some(false) || hot.get() };
                me.borrow_mut().set_power(p, &me);
            })
        };
        let nav = util::window().navigator();
        if let Ok(f) = util::get(&nav, "getBattery").dyn_into::<js_sys::Function>() {
            if let Ok(p) = f.call0(&nav) {
                let (battery, check) = (battery.clone(), check.clone());
                wasm_bindgen_futures::spawn_local(async move {
                    if let Ok(b) = wait_any(p).await {
                        *battery.borrow_mut() = Some(b);
                        check();
                    }
                });
            }
        }
        Sensors { pressure: watch_pressure(hot), _tick: Interval::new(10_000, move || check()) }
    }
}

impl Drop for Sensors {
    fn drop(&mut self) {
        if let Some((obs, _)) = &self.pressure {
            if let Ok(f) = util::get(obs, "disconnect").dyn_into::<js_sys::Function>() {
                let _ = f.call0(obs);
            }
        }
    }
}

/// Follow the CPU's pressure ("serious" or "critical" counts as hot): the observer and its
/// callback, if this browser has the API.
fn watch_pressure(hot: Rc<Cell<bool>>) -> Option<(JsValue, Closure<dyn FnMut(js_sys::Array)>)> {
    let ctor: js_sys::Function = util::get(&js_sys::global(), "PressureObserver").dyn_into().ok()?;
    let cb = Closure::<dyn FnMut(js_sys::Array)>::new(move |records: js_sys::Array| {
        let last = records.get(records.length().saturating_sub(1));
        hot.set(matches!(util::get(&last, "state").as_string().as_deref(), Some("serious" | "critical")));
    });
    let obs = js_sys::Reflect::construct(&ctor, &js_sys::Array::of1(cb.as_ref())).ok()?;
    let observe: js_sys::Function = util::get(&obs, "observe").dyn_into().ok()?;
    let p = observe.call1(&obs, &"cpu".into()).ok()?;
    // a source this device lacks rejects: nothing to follow then
    wasm_bindgen_futures::spawn_local(async move {
        let _ = wait_any(p).await;
    });
    Some((obs, cb))
}

/// Lets go of the camera lock when dropped, if still holding it.
struct Release(Option<js_sys::Function>);

impl Drop for Release {
    fn drop(&mut self) {
        if let Some(f) = self.0.take() {
            let _ = f.call0(&JsValue::NULL);
        }
    }
}

fn ideal_str(s: &str) -> js_sys::Object {
    let o = js_sys::Object::new();
    util::set(&o, "ideal", s);
    o
}
