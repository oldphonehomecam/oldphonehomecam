//! Camera mode: this device records periods with movement at full quality, with pre- and
//! post-roll, plus a still a minute, into its outbox, and uploads them to the home's agent.
//!
//! The encoder runs all the time (a keyframe every 2 s, one GOP per chunk piece); the last
//! GOPs wait in memory as the pre-roll. The detector looks at 2 frames a second. When something
//! changes, a period opens: the pre-roll and every GOP after it are written to the period's
//! outbox folder. The grouper decides when the period closes (15 s after the last change), by
//! which time the post-roll is encoded: then the record is written and the period becomes ready
//! to send, or, if it was nothing, its folder is deleted.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, VecDeque};
use std::rc::Rc;

use detect::{Closed, Detector, Grouper, Params};
use futures::channel::mpsc::{unbounded, UnboundedSender};
use futures::future::{select, Either};
use futures::StreamExt;
use leptos::prelude::*;
use media::{Codec, Sample, Track};
use proto::{Between, CameraSettings, Kind, Msg, Ms, Period, Piece, Role};
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{EncodedVideoChunk, EncodedVideoChunkType, HtmlVideoElement, OffscreenCanvas, OffscreenCanvasRenderingContext2d, VideoEncoder, VideoEncoderConfig, VideoFrame};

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
        }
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

struct Open {
    id: String,
    seq: u32,
    chunks: Vec<Piece>,
}

enum Job {
    Put(Piece, Vec<u8>, bool),
    Remove(Entry),
    DropPeriod(String),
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
    /// mono() at start, and the UTC ms it corresponds to
    t0: f64,
    utc0: Ms,
    det: Detector,
    grouper: Grouper<u32>,
    next_det: f64,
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
    jobs: UnboundedSender<Job>,
    status: Status,
}

type Shared = Rc<RefCell<State>>;

impl State {
    fn utc(&self, t: f64) -> Ms {
        self.utc0 + (t * 1000.0).round() as Ms
    }

    fn utc_us(&self, us: i64) -> Ms {
        self.utc0 + us / 1000
    }

    fn put(&self, p: Piece, bytes: Vec<u8>, staged: bool) {
        let _ = self.jobs.unbounded_send(Job::Put(p, bytes, staged));
    }

    fn piece(&self, kind: Kind, t0: Ms, t1: Ms, period: Option<&str>, seq: u32, bytes: &[u8]) -> Piece {
        Piece::new(&self.site, &self.camera, kind, t0, t1, period, seq, bytes)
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
        let Some(o) = &mut self.open else { return };
        o.seq += 1;
        let (id, seq) = (o.id.clone(), o.seq);
        let bytes = g.fragment(seq);
        let p = self.piece(Kind::Chunk, self.utc_us(g.t0), self.utc_us(g.t1), Some(&id), seq, &bytes);
        if let Some(o) = &mut self.open {
            o.chunks.push(p.clone());
        }
        self.put(p, bytes, true);
    }

    fn open_period(&mut self, t: f64) {
        let id = Period::id_for(self.utc(t));
        self.open = Some(Open { id: id.clone(), seq: 0, chunks: vec![] });
        self.status.recording.set(true);
        let from = ((t - self.settings.pre_roll_s as f64) * 1e6) as i64;
        let ring: Vec<Gop> = self.ring.drain(..).filter(|g| g.t1 > from).collect();
        if let (Some(init), Some(first)) = (&self.init, ring.first()) {
            let bytes = media::tag_init(init, &id);
            let at = self.utc_us(first.t0);
            let p = self.piece(Kind::Init, at, at, Some(&id), 0, &bytes);
            self.put(p, bytes, true);
        }
        for g in &ring {
            self.write_chunk(g);
        }
    }

    fn close_period(&mut self, closed: Option<Closed<u32>>) {
        let Some(open) = self.open.take() else { return };
        self.status.recording.set(false);
        let peaks = std::mem::take(&mut self.peaks);
        let Some(closed) = closed else {
            let _ = self.jobs.unbounded_send(Job::DropPeriod(open.id));
            return;
        };
        let mut rec = Period::from_closed(&self.site, &self.camera, &closed, |t| self.utc(t));
        rec.id = open.id.clone(); // the same start, computed once
        match &closed {
            Closed::Light(_) => {
                let _ = self.jobs.unbounded_send(Job::DropPeriod(open.id));
                let json = serde_json::to_vec(&rec).expect("records serialize");
                let p = self.piece(Kind::Period, rec.start, rec.end, Some(&rec.id), rec.rev, &json);
                self.put(p, json, false);
            }
            Closed::Motion(p) => {
                // chunks past the post-roll go
                let last = self.utc(p.end + self.settings.post_roll_s as f64);
                for c in open.chunks.iter().filter(|c| c.t0 > last) {
                    let _ = self.jobs.unbounded_send(Job::Remove(Entry { piece: c.clone(), folder: Some(open.id.clone()) }));
                }
                if let Some((t, jpeg)) = p.peak.as_ref().and_then(|k| peaks.get(&k.at)) {
                    let at = self.utc(*t);
                    let pic = self.piece(Kind::Picture, at, at, Some(&rec.id), 0, jpeg);
                    rec.picture = Some(pic.hash.clone());
                    self.put(pic, jpeg.clone(), true);
                }
                if let Some(t) = &self.track {
                    (rec.codec, rec.width, rec.height) = (Some(t.codec_string()), t.width as u32, t.height as u32);
                }
                let json = serde_json::to_vec(&rec).expect("records serialize");
                let p = self.piece(Kind::Period, rec.start, rec.end, Some(&rec.id), rec.rev, &json);
                self.put(p, json, true);
                self.status.periods.update(|n| *n += 1);
            }
        }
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
            self.status.video.set(format!("{}×{} {}", track.width, track.height, track.codec_string()));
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
        let dur = (1e6 / self.settings.fps.max(1) as f64) as u32;
        let frag = media::fragment(self.live_seq, &[Sample { data, time, duration: dur, key }]);
        send(&frag, false, key);
    }

    /// Detector, period grouping, stills: twice a second.
    fn look(&mut self, t: f64, video: &HtmlVideoElement, ctx: &OffscreenCanvasRenderingContext2d, me: &Shared) {
        if ctx.draw_image_with_html_video_element_and_dw_and_dh(video, 0.0, 0.0, detect::W as f64, detect::H as f64).is_err() {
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
            capture(me, video, 1920, 0.85, move |st, jpeg| {
                st.peaks.insert(pid, (t, jpeg));
            });
        }
        if !was && self.grouper.is_open() {
            self.open_period(t);
        } else if was && !self.grouper.is_open() {
            self.close_period(closed);
            if self.reconfigure {
                self.reconfigure = false;
                start_encoder(me, video);
            }
        }
        if let Between::Pictures { every_s } = self.settings.between {
            if t - self.last_still >= every_s as f64 {
                self.last_still = t;
                let at = self.utc(t);
                capture(me, video, 1280, 0.7, move |st, jpeg| {
                    let p = st.piece(Kind::Still, at, at, None, 0, &jpeg);
                    st.put(p, jpeg, false);
                });
            }
        }
    }
}

/// A JPEG of the current video frame, at most `max_w` wide; `then` stores it.
fn capture(me: &Shared, video: &HtmlVideoElement, max_w: u32, q: f64, then: impl FnOnce(&mut State, Vec<u8>) + 'static) {
    let (me, video) = (me.clone(), video.clone());
    wasm_bindgen_futures::spawn_local(async move {
        match jpeg(&video, max_w, q).await {
            Ok(b) => then(&mut me.borrow_mut(), b),
            Err(e) => web_sys::console::warn_1(&format!("picture: {e}").into()),
        }
    });
}

pub async fn jpeg(video: &HtmlVideoElement, max_w: u32, q: f64) -> Res<Vec<u8>> {
    let (vw, vh) = (video.video_width().max(1), video.video_height().max(1));
    let w = vw.min(max_w);
    let h = (vh as f64 * w as f64 / vw as f64).round() as u32;
    let c = OffscreenCanvas::new(w, h).map_err(msg)?;
    let ctx: OffscreenCanvasRenderingContext2d = c.get_context("2d").map_err(msg)?.ok_or("no 2d context")?.unchecked_into();
    ctx.draw_image_with_html_video_element_and_dw_and_dh(video, 0.0, 0.0, w as f64, h as f64).map_err(msg)?;
    let o = web_sys::ImageEncodeOptions::new();
    o.set_type("image/jpeg");
    o.set_quality(q);
    let blob: web_sys::Blob = wait(c.convert_to_blob_with_options(&o).map_err(msg)?).await?;
    Ok(util::bytes(&wait_any(blob.array_buffer()).await?))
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
fn start_encoder(me: &Shared, video: &HtmlVideoElement) {
    let (me, video) = (me.clone(), video.clone());
    wasm_bindgen_futures::spawn_local(async move {
        let (max_h, fps, viewers) = {
            let st = me.borrow();
            (st.settings.max_height, st.settings.fps.clamp(1, 30), st.viewers.clone())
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
        let s = me.borrow().status;
        let on_err = Closure::<dyn FnMut(JsValue)>::new(move |e: JsValue| s.state.set(format!("encoder error: {}", msg(e))));
        let init = web_sys::VideoEncoderInit::new(on_err.as_ref().unchecked_ref(), on_out.as_ref().unchecked_ref());
        let enc = match VideoEncoder::new(&init) {
            Ok(e) => e,
            Err(e) => return s.state.set(format!("no video encoder: {}", msg(e))),
        };
        if let Err(e) = enc.configure(&cfg) {
            return s.state.set(format!("encoder refused {codec} {w}×{h}: {}", msg(e)));
        }
        let mut st = me.borrow_mut();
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
        let r = match j {
            Job::Put(p, bytes, staged) => outbox.put(&p, &bytes, staged).await,
            Job::Remove(e) => outbox.remove(&e).await,
            Job::DropPeriod(id) => outbox.drop_period(&id).await,
        };
        if let Err(e) = r {
            status.state.set(format!("storage: {e}"));
        }
    }
}

/// Talks to the agent: hello, settings, sending what the outbox holds, live requests.
async fn uploader(me: Shared, outbox: Outbox, name: String, video: HtmlVideoElement) {
    let (site, camera, status) = {
        let st = me.borrow();
        (st.site.clone(), st.camera.clone(), st.status)
    };
    loop {
        status.link.set("looking for the home's agent…".into());
        let (link, mut inc) = match Link::agent(&site).await {
            Ok(l) => l,
            Err(e) => {
                status.link.set(format!("not connected ({e}); recording into this device, retrying"));
                let open = me.borrow().open.as_ref().map(|o| o.id.clone());
                if let Ok((_, total)) = outbox.ready(open.as_deref()).await {
                    status.outbox.update(|o| o.1 = total);
                }
                sleep(10_000).await;
                continue;
            }
        };
        let link = Rc::new(link);
        let codecs = encodable(video.video_width(), video.video_height()).await;
        let _ = link.send(&Msg::Hello { role: Role::Camera, version: 1, site: site.clone(), camera: Some(camera.clone()), name: Some(name.clone()), codecs });
        let mut inflight: HashMap<String, Entry> = HashMap::new();
        let (mut last_offer, mut last_progress) = (f64::MIN, mono());
        loop {
            if inflight.is_empty() && mono() - last_offer > 2.0 {
                last_offer = mono();
                let open = me.borrow().open.as_ref().map(|o| o.id.clone());
                match outbox.ready(open.as_deref()).await {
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
                In::Text(Msg::Welcome { site_name, settings, codecs, .. }) => {
                    status.link.set(format!("connected to {site_name}"));
                    let mut st = me.borrow_mut();
                    st.link = Some(link.clone());
                    let s = settings.unwrap_or(st.settings);
                    let changed = s.max_height != st.settings.max_height || s.fps != st.settings.fps || codecs != st.viewers;
                    st.settings = s;
                    st.viewers = codecs;
                    util::local_set("hc_settings", &serde_json::to_string(&s).unwrap_or_default());
                    util::local_set("hc_viewers", &serde_json::to_string(&st.viewers).unwrap_or_default());
                    if changed {
                        if st.open.is_some() {
                            st.reconfigure = true;
                        } else {
                            drop(st);
                            start_encoder(&me, &video);
                        }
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
                In::Text(Msg::Error { message }) => {
                    status.link.set(format!("the agent refused: {message}"));
                    sleep(20_000).await;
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
}

/// Everything a running camera holds; dropping it stops the camera.
pub struct Running {
    _tick: Interval,
    stream: web_sys::MediaStream,
    me: Shared,
    _wake: Option<JsValue>,
}

impl Drop for Running {
    fn drop(&mut self) {
        for t in self.stream.get_tracks() {
            t.unchecked_into::<web_sys::MediaStreamTrack>().stop();
        }
        if let Some(e) = self.me.borrow_mut().enc.take() {
            let _ = e.enc.close();
        }
    }
}

fn saved<T: serde::de::DeserializeOwned>(key: &str) -> Option<T> {
    serde_json::from_str(&util::local_get(key)?).ok()
}

/// Start recording on `video`. The camera's id is this device's id.
pub async fn start(site: String, name: String, video: HtmlVideoElement, status: Status) -> Res<Running> {
    let settings: CameraSettings = saved("hc_settings").unwrap_or_default();
    let camera = util::device_id();
    status.state.set("asking for the camera…".into());
    let nav = util::window().navigator();
    let md = nav.media_devices().map_err(msg)?;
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
    util::set(&v, "facingMode", ideal_str("environment"));
    c.set_video(&v);
    c.set_audio(&JsValue::FALSE);
    let stream: web_sys::MediaStream = wait(md.get_user_media_with_constraints(&c).map_err(msg)?).await?;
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
    let wake = match wait_any(nav.wake_lock().request(web_sys::WakeLockType::Screen)).await {
        Ok(w) => Some(w),
        Err(_) => None,
    };

    let outbox = Outbox::open(&site, &camera).await?;
    let (jobs, rx) = unbounded();
    wasm_bindgen_futures::spawn_local(writer(outbox.clone(), rx, status));
    let params = Params::default();
    let me: Shared = Rc::new(RefCell::new(State {
        site: site.clone(),
        camera,
        settings,
        viewers: saved("hc_viewers").unwrap_or_default(),
        t0: mono(),
        utc0: util::now_ms(),
        det: Detector::new(&params),
        grouper: Grouper::new(&params),
        next_det: 0.0,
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
        jobs,
        status,
    }));
    start_encoder(&me, &video);

    let canvas = OffscreenCanvas::new(detect::W as u32, detect::H as u32).map_err(msg)?;
    let opts = js_sys::Object::new();
    util::set(&opts, "willReadFrequently", true);
    let ctx: OffscreenCanvasRenderingContext2d = canvas.get_context_with_context_options("2d", &opts).map_err(msg)?.ok_or("no 2d context")?.unchecked_into();
    let (m, v) = (me.clone(), video.clone());
    let fps = settings.fps.clamp(1, 30);
    let tick = Interval::new((1000 / fps) as i32, move || {
        let mut st = m.borrow_mut();
        let t = mono() - st.t0;
        if v.ready_state() < 2 {
            return;
        }
        let key_every = (st.settings.fps.max(1) * 2) as u64;
        if let Some(e) = &st.enc {
            if e.enc.state() == web_sys::CodecState::Configured && e.enc.encode_queue_size() <= 3 {
                let init = web_sys::VideoFrameInit::new();
                // web-sys declares this an i32 (35 minutes of microseconds); it is a 64-bit number
                util::set(&init, "timestamp", (t * 1e6).round());
                if let Ok(frame) = VideoFrame::new_with_html_video_element_and_video_frame_init(&v, &init) {
                    let o = web_sys::VideoEncoderEncodeOptions::new();
                    o.set_key_frame(st.frames % key_every == 0);
                    if e.enc.encode_with_options(&frame, &o).is_ok() {
                        st.frames += 1;
                    }
                    frame.close();
                }
            }
        }
        if t >= st.next_det {
            st.next_det = t + 0.5;
            let me2 = m.clone();
            st.look(t, &v, &ctx, &me2);
        }
    });
    status.state.set("recording periods with movement".into());
    wasm_bindgen_futures::spawn_local(uploader(me.clone(), outbox, name, video));
    Ok(Running { _tick: tick, stream, me, _wake: wake })
}

fn ideal_str(s: &str) -> js_sys::Object {
    let o = js_sys::Object::new();
    util::set(&o, "ideal", s);
    o
}
