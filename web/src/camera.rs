//! Camera mode: this device records recordings with movement at full quality, with pre- and
//! post-roll, plus a still a minute, into its outbox, and uploads them to the home computer.
//!
//! The recording itself is `recorder` (the same core as the Android app and the Linux camera):
//! this page gives it frames (gray, twice a second, for the detector), the `WebCodecs` encoder's
//! output, the JPEGs it asks for, and battery and heat; and keeps what it makes in the OPFS
//! outbox until the home computer has it.
//!
//! Frames come from a track processor where the browser has one (it keeps running in a hidden
//! tab, where timers slow down), else from the video element on a timer.

use crate::locales::{fill, w};

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use domain::{Between, CameraSettings, Ms, Piece, Power, Recording};
use futures::StreamExt;
use futures::channel::mpsc::{UnboundedSender, unbounded};
use futures::future::{Either, select};
use leptos::prelude::*;
use media::{Codec, Track};
use protocol::{Msg, Role};
use recorder::upload::{Step, Upload};
use recorder::{Out, Rec};
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{EncodedVideoChunk, EncodedVideoChunkType, HtmlVideoElement, MediaStreamTrack, OffscreenCanvas, OffscreenCanvasRenderingContext2d, VideoEncoder, VideoEncoderConfig, VideoFrame};

use crate::key::{self, DeviceKey};
use crate::net::{In, Link};
use crate::outbox::{Entry, Outbox};
use crate::sound::{SpeakError, Speaker};
use crate::util::{self, Interval, Res, mono, msg, sleep, wait, wait_any};

/// Where the camera stands with the home computer.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub enum Conn {
    /// not running
    #[default]
    Off,
    /// looking for the home computer
    Looking,
    /// the home computer can't be reached: recording here, trying again
    Away,
    /// the owner hasn't approved this camera yet
    Waiting,
    /// the home computer said no: its words
    Refused(String),
    /// in, sending to this home (its name)
    In(String),
}

/// Why the camera stopped by itself.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Why {
    /// the camera went away (unplugged, taken by another app)
    Gone,
    /// no video for 15 s
    NoVideo,
    /// the same camera was started again elsewhere
    Replaced,
    /// the owner removed this camera
    Removed,
    /// the browser's video encoder failed: its words
    Encoder(String),
}

/// Why this device's camera can't be opened.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum NoCamera {
    /// the person or the browser said no
    Blocked,
    /// no camera at all
    Missing,
    /// another app holds it
    Busy,
    /// the page isn't on HTTPS, so browsers don't offer the camera
    Insecure,
    Other(String),
}

/// What the page shows.
#[derive(Clone, Copy)]
pub struct Status {
    pub conn: RwSignal<Conn>,
    /// the outbox can't be written: why
    pub storage: RwSignal<Option<String>>,
    /// pieces waiting, bytes
    pub outbox: RwSignal<(usize, u64)>,
    pub is_recording: RwSignal<bool>,
    pub live: RwSignal<bool>,
    pub video: RwSignal<String>,
    pub recordings: RwSignal<u32>,
    /// the camera stopped by itself: the page lets go of it
    pub failed: RwSignal<Option<Why>>,
    pub power: RwSignal<Power>,
    /// what it keeps between videos (the owner's setting)
    pub between: RwSignal<Between>,
    /// the owner's voice plays here now
    pub speaking: RwSignal<bool>,
    /// it didn't: browsers play sound only on a page someone touched
    pub needs_tap: RwSignal<bool>,
}

impl Status {
    pub fn new() -> Self {
        Self {
            conn: RwSignal::new(Conn::Off),
            storage: RwSignal::new(None),
            outbox: RwSignal::new((0, 0)),
            is_recording: RwSignal::new(false),
            live: RwSignal::new(false),
            video: RwSignal::new(String::new()),
            recordings: RwSignal::new(0),
            failed: RwSignal::new(None),
            power: RwSignal::new(Power::default()),
            between: RwSignal::new(CameraSettings::default().between),
            speaking: RwSignal::new(false),
            needs_tap: RwSignal::new(false),
        }
    }

    /// Back to "not running".
    pub fn reset(&self) {
        self.conn.set(Conn::Off);
        self.storage.set(None);
        self.is_recording.set(false);
        self.live.set(false);
        self.video.set(String::new());
        self.recordings.set(0);
        self.failed.set(None);
        self.power.set(Power::default());
        self.speaking.set(false);
        self.needs_tap.set(false);
    }

    /// What waits here fills the room there is for it: the oldest of it goes.
    pub fn full(&self) -> bool {
        // a whole video goes at a time, so it hovers a little under the limit
        self.outbox.get().1 + (100 << 20) > crate::outbox::CAP
    }
}

/// What [`start`] says when this browser already runs a camera in another tab.
pub enum StartError {
    OtherTab,
    Detail(String),
}

impl StartError {
    pub fn words(self) -> String {
        match self {
            Self::OtherTab => w().camera.stopped_in_another_tab.into(),
            Self::Detail(detail) => detail,
        }
    }
}

impl From<String> for StartError {
    fn from(detail: String) -> Self {
        Self::Detail(detail)
    }
}

/// Where an open recording is remembered, to finish it if the page dies.
const OPEN_KEY: &str = "hc_open";

enum Job {
    Put(Piece, Vec<u8>),
    Remove(Entry),
}

/// The recording's device here: the outbox writer, localStorage for the open recording, the link
/// for live video.
struct WebOut {
    jobs: UnboundedSender<Job>,
    link: Option<Rc<Link>>,
}

impl Out for WebOut {
    fn put(&mut self, p: &Piece, bytes: &[u8]) {
        let _ = self.jobs.unbounded_send(Job::Put(p.clone(), bytes.to_vec()));
    }

    fn remove(&mut self, p: &Piece) {
        let _ = self.jobs.unbounded_send(Job::Remove(Entry { piece: p.clone(), folder: None }));
    }

    fn open(&mut self, rec: Option<&Recording>) {
        util::local_set(OPEN_KEY, &rec.and_then(|r| serde_json::to_string(r).ok()).unwrap_or_default());
    }

    fn live(&mut self, frame: Vec<u8>) {
        if let Some(l) = &self.link {
            let _ = l.send_bin_now(&frame);
        }
    }

    fn live_backlog(&self) -> usize {
        self.link.as_ref().map_or(0, |l| l.buffered() as usize)
    }

    fn now_ms(&self) -> Ms {
        util::now_ms()
    }
}

struct Enc {
    encoder: VideoEncoder,
    codec: String,
    width: u32,
    height: u32,
    _cbs: (Closure<dyn FnMut(JsValue, JsValue)>, util::Handler),
}

struct State {
    rec: Rec<WebOut>,
    video: HtmlVideoElement,
    /// `mono()` at start: frame times count from here
    t0: f64,
    next_frame: f64,
    /// `mono()` of the last frame from the camera
    last_frame: f64,
    frames: u64,
    enc: Option<Enc>,
    /// the (height, fps) the encoder runs; the recording says when to change it
    encoding: (u32, u32),
    stopped: bool,
    status: Status,
}

type Shared = Rc<RefCell<State>>;

impl State {
    /// Stop by itself: the page shows `why` and lets go of the camera.
    fn fail(&mut self, why: Why) {
        if self.stopped {
            return;
        }
        self.stop();
        self.status.failed.set(Some(why));
    }

    /// Stop recording: a recording still open ends where its chunks do.
    fn stop(&mut self) {
        self.stopped = true;
        self.rec.stop();
        self.rec.out.link = None;
        self.status.is_recording.set(false);
    }

    /// New battery or heat readings: the recording lowers or restores the quality; tell the home computer.
    fn set_power(&mut self, p: Power) {
        if p == self.rec.power {
            return;
        }
        self.rec.power = p;
        self.status.power.set(p);
        if let Some(l) = &self.rec.out.link {
            let _ = l.send(&Msg::Power(p));
        }
    }

    /// An encoded frame.
    #[allow(clippy::needless_pass_by_value, reason = "the encoder's callback hands the chunk over")]
    fn chunk(&mut self, chunk: EncodedVideoChunk, meta: JsValue) {
        let mut data = vec![0u8; chunk.byte_length() as usize];
        if chunk.copy_to_with_u8_slice(&mut data).is_err() {
            return;
        }
        let config = util::get(&meta, "decoderConfig");
        if !config.is_undefined() {
            self.new_track(&config);
        }
        let key = chunk.type_() == EncodedVideoChunkType::Key;
        self.rec.sample(chunk.timestamp() as i64, data, key);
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
        self.rec.set_track(Track { codec, width: e.width as u16, height: e.height as u16 });
        self.status.video.set(self.rec.video.clone());
    }

    /// Give the detector a frame (twice a second): pictures it wants, and a new encoder when the
    /// size or rate should change.
    fn look(&mut self, t_us: i64, frame: &VideoFrame, ctx: &OffscreenCanvasRenderingContext2d, me: &Shared) {
        if ctx.draw_image_with_video_frame_and_dw_and_dh(frame, 0.0, 0.0, detect::W as f64, detect::H as f64).is_err() {
            return;
        }
        let Ok(img) = ctx.get_image_data(0, 0, detect::W as i32, detect::H as i32) else { return };
        let px = img.data();
        let gray: Vec<u8> = px.as_chunks::<4>().0.iter().map(|p| ((77 * u32::from(p[0]) + 150 * u32::from(p[1]) + 29 * u32::from(p[2]) + 128) >> 8) as u8).collect();
        for want in self.rec.gray(t_us, &gray, detect::W, detect::H, detect::W) {
            let (max_w, q) = if want.still { (1280, 0.7) } else { (1920, 0.85) };
            capture(me, frame, max_w, q, move |st, jpeg| st.rec.jpeg(want.id, jpeg));
        }
        self.status.is_recording.set(self.rec.is_recording());
        self.status.recordings.set(self.rec.recordings);
        if !self.rec.is_recording() && self.rec.encode != self.encoding {
            start_encoder(me);
        }
    }
}

/// A JPEG of `frame`, at most `max_w` wide: drawn now, encoded later; `then` stores it.
fn capture(me: &Shared, frame: &VideoFrame, max_w: u32, q: f64, then: impl FnOnce(&mut State, Vec<u8>) + 'static) {
    let (vw, vh) = (frame.display_width().max(1), frame.display_height().max(1));
    let w = vw.min(max_w);
    let h = (f64::from(vh) * f64::from(w) / f64::from(vw)).round() as u32;
    let drawn = (|| -> Res<OffscreenCanvas> {
        let c = OffscreenCanvas::new(w, h).map_err(msg)?;
        let ctx: OffscreenCanvasRenderingContext2d = c.get_context("2d").map_err(msg)?.ok_or_else(|| crate::locales::w().camera.no_2d_context)?.unchecked_into();
        ctx.draw_image_with_video_frame_and_dw_and_dh(frame, 0.0, 0.0, f64::from(w), f64::from(h)).map_err(msg)?;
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
#[allow(clippy::needless_pass_by_value, reason = "the frame is handed over: it is closed here")]
fn on_frame(me: &Shared, frame: VideoFrame, ctx: &OffscreenCanvasRenderingContext2d) {
    let mut st = me.borrow_mut();
    st.last_frame = mono();
    let t = mono() - st.t0;
    let t_us = (t * 1e6).round() as i64;
    let fps = st.encoding.1.clamp(1, 30);
    let step = 1.0 / f64::from(fps);
    if st.stopped || t < st.next_frame - 0.005 {
        frame.close();
        return;
    }
    st.next_frame = if st.next_frame + step < t { t + step } else { st.next_frame + step };
    let key_every = u64::from(fps * 2);
    if let Some(e) = &st.enc
        && e.encoder.state() == web_sys::CodecState::Configured
        && e.encoder.encode_queue_size() <= 3
    {
        let init = web_sys::VideoFrameInit::new();
        // web-sys declares this an i32 (35 minutes of microseconds); it is a 64-bit number
        util::set(&init, "timestamp", t_us as f64);
        if let Ok(copy) = VideoFrame::new_with_video_frame_and_video_frame_init(&frame, &init) {
            let o = web_sys::VideoEncoderEncodeOptions::new();
            o.set_key_frame(st.frames.is_multiple_of(key_every));
            if e.encoder.encode_with_options(&copy, &o).is_ok() {
                st.frames += 1;
            }
            copy.close();
        }
    }
    if st.rec.wants_gray(t_us) {
        st.look(t_us, &frame, ctx, me);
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

/// Codec strings by family, for the resolution, the best first. H.264 has several: some phones make
/// only the simpler ones (High, Main, Constrained Baseline, Baseline).
fn codecs_for(family: &str, height: u32) -> Vec<String> {
    match family {
        "av01" => vec!["av01.0.08M.08".into()],
        "vp09" => vec!["vp09.00.40.08".into()],
        _ => ["6400", "4d00", "42e0", "4200"].map(|profile| format!("avc1.{profile}{}", if height > 720 { "28" } else { "1f" })).to_vec(),
    }
}

/// The best of a family that this browser encodes at this size.
async fn best(family: &str, w: u32, h: u32, fps: u32) -> Option<VideoEncoderConfig> {
    for codec in codecs_for(family, h) {
        let c = encoder_config(&codec, w, h, fps);
        if supported(&c).await {
            return Some(c);
        }
    }
    None
}

fn encoder_config(codec: &str, w: u32, h: u32, fps: u32) -> VideoEncoderConfig {
    let c = VideoEncoderConfig::new(codec, h, w);
    let base = if h > 720 {
        4e6
    } else if h > 480 {
        2.5e6
    } else {
        1.2e6
    };
    // VP9 and AV1 reach the same quality with less
    c.set_bitrate(if codec.starts_with("avc1") { base } else { base * 0.6 } as u32);
    c.set_framerate(f64::from(fps));
    c.set_bitrate_mode(web_sys::VideoEncoderBitrateMode::Variable);
    c.set_latency_mode(web_sys::LatencyMode::Quality);
    // H.264 comes as AVC (length-prefixed, avcC in decoderConfig.description): WebCodecs' default
    c
}

async fn supported(c: &VideoEncoderConfig) -> bool {
    // the answer is a plain object: browsers have no `VideoEncoderSupport` class to check it against
    match wait_any(VideoEncoder::is_config_supported(c)).await {
        Ok(s) => s.unchecked_into::<web_sys::VideoEncoderSupport>().get_supported().unwrap_or(false),
        Err(_) => false,
    }
}

/// Codec families this browser encodes at this size.
pub async fn encodable(w: u32, h: u32) -> Vec<String> {
    let mut out = vec![];
    for fam in ["avc1", "vp09", "av01"] {
        if best(fam, w, h, 15).await.is_some() {
            out.push(fam.to_string());
        }
    }
    out
}

/// The encoder size for this video under `max_height` (even numbers).
fn target_size(vw: u32, vh: u32, max_h: u32) -> (u32, u32) {
    let h = vh.min(max_h.max(240));
    let w = (f64::from(vw) * f64::from(h) / f64::from(vh.max(1))).round() as u32;
    (w & !1, h & !1)
}

/// (Re)start the encoder for the current settings: H.264, which every viewer plays; VP9 on a device
/// that makes no H.264.
fn start_encoder(me: &Shared) {
    let me = me.clone();
    wasm_bindgen_futures::spawn_local(async move {
        let (max_h, fps, video) = {
            let mut st = me.borrow_mut();
            // noted now: frames that come while the browser answers don't start it again
            st.encoding = st.rec.encode;
            let (h, fps) = st.encoding;
            (h, fps.clamp(1, 30), st.video.clone())
        };
        let (w, h) = target_size(video.video_width(), video.video_height(), max_h);
        let mut cfg = best("avc1", w, h, fps).await;
        if cfg.is_none() {
            cfg = best("vp09", w, h, fps).await;
        }
        let Some(cfg) = cfg else { return me.borrow_mut().fail(Why::Encoder(fill(crate::locales::w().camera.resolution_error, &[("w", &w), ("h", &h)]))) };
        let codec = cfg.get_codec();
        let m = me.clone();
        let on_out = Closure::<dyn FnMut(JsValue, JsValue)>::new(move |chunk: JsValue, meta: JsValue| {
            m.borrow_mut().chunk(chunk.unchecked_into(), meta);
        });
        let m = me.clone();
        let on_err = Closure::<dyn FnMut(JsValue)>::new(move |e: JsValue| m.borrow_mut().fail(Why::Encoder(msg(e))));
        let init = web_sys::VideoEncoderInit::new(on_err.as_ref().unchecked_ref(), on_out.as_ref().unchecked_ref());
        let enc = match VideoEncoder::new(&init) {
            Ok(e) => e,
            Err(e) => return me.borrow_mut().fail(Why::Encoder(msg(e))),
        };
        if let Err(e) = enc.configure(&cfg) {
            return me.borrow_mut().fail(Why::Encoder(format!("{w}×{h}: {}", msg(e))));
        }
        let mut st = me.borrow_mut();
        if st.stopped {
            let _ = enc.close();
            return;
        }
        if let Some(old) = st.enc.take() {
            let _ = old.encoder.close();
        }
        st.rec.new_encoder();
        st.frames = 0;
        st.enc = Some(Enc { encoder: enc, codec, width: w, height: h, _cbs: (on_out, on_err) });
    });
}

/// Writes outbox jobs one after another.
async fn writer(outbox: Outbox, mut jobs: futures::channel::mpsc::UnboundedReceiver<Job>, status: Status) {
    while let Some(j) = jobs.next().await {
        match j {
            Job::Put(p, bytes) => match outbox.put(&p, &bytes).await {
                Err(e) => status.storage.set(Some(e)),
                Ok(()) if status.storage.get_untracked().is_some() => status.storage.set(None),
                Ok(()) => {}
            },
            // may be sent already, and gone
            Job::Remove(e) => {
                let _ = outbox.remove(&e).await;
            }
        }
    }
}

/// Talks to the home computer: hello and the key's proof, then the exchange every camera follows
/// (`recorder::upload`): settings, sending what the outbox holds, live requests. Ends when the
/// camera stops.
/// `fresh`: a person started it (not turned back on after a reload): it may ask again to join a
/// home whose owner removed it.
async fn uploader(me: Shared, outbox: Outbox, name: String, key: DeviceKey, speaker: Option<Rc<Speaker>>, mut fresh: bool) {
    let (home_id, camera, status, video) = {
        let st = me.borrow();
        (st.rec.home_id.clone(), st.rec.camera.clone(), st.status, st.video.clone())
    };
    let stopped = || me.borrow().stopped;
    let mut approving = false;
    while !stopped() {
        count(&outbox, status).await;
        if !approving && status.conn.get_untracked() != Conn::Away {
            status.conn.set(Conn::Looking);
        }
        let (link, mut inc) = match Link::camera(&home_id).await {
            Ok(l) => l,
            Err(e) => {
                web_sys::console::warn_1(&format!("camera: can't reach the home: {e}").into());
                status.conn.set(Conn::Away);
                sleep(10_000).await;
                continue;
            }
        };
        let link = Rc::new(link);
        let codecs = encodable(video.video_width(), video.video_height()).await;
        let _ = link.send(&Msg::Hello {
            role: Role::Camera,
            version: protocol::VERSION,
            home_id: home_id.clone(),
            camera: Some(camera.clone()),
            name: Some(name.clone()),
            codecs,
            key: Some(key.public.clone()),
            fresh,
            talks: speaker.is_some(),
        });
        fresh = false;
        let mut up = Upload::<Entry>::new(mono());
        while !stopped() {
            if up.due(mono()) {
                offer(&outbox, &link, &mut up, status).await;
            }
            let m = match select(Box::pin(inc.recv()), Box::pin(sleep(1000))).await {
                Either::Left((m, _)) => m,
                Either::Right(_) => continue,
            };
            let m = match m {
                In::Text(m) => m,
                In::Closed => break,
                In::Bin(_) => continue,
            };
            match up.on_message(m, mono()) {
                Step::Prove(nonce) => match key.sign(&nonce).await {
                    Ok(sig) => {
                        let _ = link.send(&Msg::Proof { sig });
                    }
                    Err(e) => {
                        status.conn.set(Conn::Refused(fill(w().camera.this_device_couldnt_prove_it, &[("e", &e)])));
                        break;
                    }
                },
                Step::Welcome { home_name, settings, .. } => {
                    approving = false;
                    status.conn.set(Conn::In(home_name));
                    welcome(&me, &link, settings);
                }
                Step::Send(wanted) => send_wanted(&outbox, &link, &mut up, wanted).await,
                Step::Done { pieces, prune } => sent(&outbox, status, pieces, prune).await,
                Step::Live(on) => {
                    me.borrow_mut().rec.set_live(on);
                    status.live.set(on);
                }
                Step::Say { id, volume, pcm } => {
                    if let Some(s) = speaker.clone() {
                        // waiting for the browser's word holds nothing else back
                        wasm_bindgen_futures::spawn_local(speak(s, link.clone(), status, id, volume, pcm));
                    }
                }
                Step::Forget(recording) => {
                    let _ = outbox.forget(&recording).await;
                    count(&outbox, status).await;
                }
                Step::Replaced => {
                    me.borrow_mut().fail(Why::Replaced);
                    break;
                }
                Step::Removed => {
                    me.borrow_mut().fail(Why::Removed);
                    break;
                }
                Step::Refused { status: why, approving: a, wait_s } => {
                    approving = a;
                    status.conn.set(if a { Conn::Waiting } else { Conn::Refused(why.trim_start_matches("the home computer refused: ").to_string()) });
                    sleep(wait_s as i32 * 1000).await;
                    break;
                }
                // the browser checks the page's certificate itself
                Step::Home(_) | Step::Nothing => {}
            }
        }
        unlinked(&me, status).await;
    }
    status.conn.set(Conn::Off);
}

/// Offer the home computer what waits in the outbox.
async fn offer(outbox: &Outbox, link: &Link, up: &mut Upload<Entry>, status: Status) {
    match outbox.ready().await {
        Ok((ready, total)) => {
            status.outbox.set((ready.len(), total));
            if let Some(have) = up.offer(ready, mono()) {
                let _ = link.send(&have);
            }
        }
        Err(e) => status.storage.set(Some(e)),
    }
}

/// Play what the owner says, and tell the home how that went.
async fn speak(speaker: Rc<Speaker>, link: Rc<Link>, status: Status, id: u32, volume: u8, pcm: Vec<i16>) {
    let error = speaker.play(&pcm, volume).await.err();
    let plays = error.is_none();
    status.needs_tap.try_set(matches!(error, Some(SpeakError::NeedsTap)));
    let error = error.map(SpeakError::wire_text);
    let _ = link.send(&Msg::Said(protocol::Said { id, error }));
    if plays {
        status.speaking.try_set(true);
        sleep((pcm.len() as f64 / f64::from(protocol::voice::RATE) * 1000.0) as i32).await;
        status.speaking.try_set(false);
    }
}

/// What waits in the outbox, for the page.
async fn count(outbox: &Outbox, status: Status) {
    if let Ok((ready, total)) = outbox.ready().await {
        status.outbox.set((ready.len(), total));
    }
}

/// A link ended: no live video, and a moment before the next one, unless the camera stopped (a
/// server that restarts is back by then; trying too early costs `uploader`'s 10 s).
async fn unlinked(me: &Shared, status: Status) {
    let stopped = {
        let mut st = me.borrow_mut();
        st.rec.out.link = None;
        st.rec.set_live(false);
        st.stopped
    };
    status.live.set(false);
    if !stopped {
        sleep(1_500).await;
    }
}

/// Send what the home computer wants: offered now, or a kept video someone is watching.
async fn send_wanted(outbox: &Outbox, link: &Link, up: &mut Upload<Entry>, wanted: Vec<(String, Option<Entry>)>) {
    for (h, offered) in wanted {
        let bytes = match offered {
            Some(e) => outbox.read(&e).await.ok(),
            None => outbox.kept(&h).await,
        };
        let Some(bytes) = bytes else {
            up.lost(&h);
            continue;
        };
        for f in protocol::piece_frames(&h, &bytes) {
            if link.send_bin(&f).await.is_err() {
                break;
            }
        }
    }
}

/// The home computer has these: drop each, or keep its video on the camera, within the home's limits.
async fn sent(outbox: &Outbox, status: Status, pieces: Vec<(Entry, bool)>, prune: Option<domain::CameraRetention>) {
    for (e, keep) in pieces {
        let _ = if keep { outbox.keep(&e).await } else { outbox.remove(&e).await };
        status.outbox.update(|o| {
            o.0 = o.0.saturating_sub(1);
            o.1 = o.1.saturating_sub(e.piece.size);
        });
    }
    if let Some(h) = prune {
        let _ = outbox.prune_kept(h.gb, h.days, util::now_ms()).await;
    }
}

/// In with the home computer: send pieces and power on this link, and take the owner's settings. A
/// new size or rate follows by itself once no recording is open.
fn welcome(me: &Shared, link: &Rc<Link>, settings: Option<CameraSettings>) {
    let mut st = me.borrow_mut();
    st.rec.out.link = Some(link.clone());
    if st.rec.power != Power::default() {
        let _ = link.send(&Msg::Power(st.rec.power));
    }
    let s = settings.unwrap_or(st.rec.settings);
    st.status.between.set(s.between);
    st.rec.settings = s;
    util::local_set("hc_settings", &serde_json::to_string(&s).unwrap_or_default());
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
    rx.await.map_err(|_| w().camera.the_browser_dropped_the_camera.to_string())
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
            let _ = e.encoder.close();
        }
        drop(st);
        for t in self.stream.get_tracks() {
            let t: MediaStreamTrack = t.unchecked_into();
            t.set_onended(None);
            t.stop();
        }
        let _ = util::window().document().map(|d| d.remove_event_listener_with_callback("visibilitychange", self.on_visible.as_ref().unchecked_ref()));
        if let Some(w) = self.wake.borrow_mut().take()
            && let Ok(f) = util::get(&w, "release").dyn_into::<js_sys::Function>()
        {
            let _ = f.call0(&w);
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
pub async fn open(facing: &str) -> Result<web_sys::MediaStream, NoCamera> {
    let settings: CameraSettings = saved("hc_settings").unwrap_or_default();
    let md = util::window().navigator().media_devices().map_err(|e| NoCamera::Other(msg(e)))?;
    let c = web_sys::MediaStreamConstraints::new();
    let v = js_sys::Object::new();
    let ideal = |x: f64| {
        let o = js_sys::Object::new();
        util::set(&o, "ideal", x);
        o
    };
    util::set(&v, "height", ideal(f64::from(settings.max_height)));
    util::set(&v, "width", ideal((f64::from(settings.max_height) * 16.0 / 9.0).round()));
    util::set(&v, "frameRate", ideal(f64::from(settings.fps)));
    util::set(&v, "facingMode", ideal_str(facing));
    c.set_video(&v);
    c.set_audio(&JsValue::FALSE);
    let asked = md.get_user_media_with_constraints(&c).map_err(|e| NoCamera::Other(msg(e)))?;
    match wasm_bindgen_futures::JsFuture::from(asked).await {
        Ok(s) => s.dyn_into().map_err(|_| NoCamera::Other(w().camera.stopped_no_video.into())),
        Err(e) => Err(match util::get(&e, "name").as_string().as_deref() {
            Some("NotAllowedError" | "SecurityError") => NoCamera::Blocked,
            Some("NotFoundError" | "OverconstrainedError") => NoCamera::Missing,
            Some("NotReadableError" | "AbortError") => NoCamera::Busy,
            _ => NoCamera::Other(msg(e)),
        }),
    }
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
pub async fn start(home_id: String, name: String, video: HtmlVideoElement, stream: web_sys::MediaStream, status: Status, fresh: bool) -> Result<Running, StartError> {
    let release = camera_lock().await?.ok_or(StartError::OtherTab)?;
    // let go of the lock if anything below fails
    let mut guard = Release(Some(release.clone()));
    let key = key::device_key().await?;
    let settings: CameraSettings = saved("hc_settings").unwrap_or_default();
    status.between.set(settings.between);
    let camera = key.id.clone();
    let nav = util::window().navigator();
    let track: MediaStreamTrack = stream.get_video_tracks().get(0).dyn_into().map_err(|_| w().camera.stopped_no_video.to_string())?;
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

    let outbox = Outbox::open(&home_id, &camera).await?;
    let (jobs, rx) = unbounded();
    wasm_bindgen_futures::spawn_local(writer(outbox.clone(), rx, status));
    let mut rec = Rec::new(&home_id, &camera, settings, WebOut { jobs, link: None });
    rec.recover(saved::<Recording>(OPEN_KEY));
    let me: Shared = Rc::new(RefCell::new(State { encoding: rec.encode, rec, video: video.clone(), t0: mono(), next_frame: 0.0, last_frame: mono(), frames: 0, enc: None, stopped: false, status }));
    start_encoder(&me);

    let canvas = OffscreenCanvas::new(detect::W as u32, detect::H as u32).map_err(msg)?;
    let opts = js_sys::Object::new();
    util::set(&opts, "willReadFrequently", true);
    let ctx: OffscreenCanvasRenderingContext2d = canvas.get_context_with_context_options("2d", &opts).map_err(msg)?.ok_or_else(|| w().camera.no_2d_context.to_string())?.unchecked_into();
    let processor = read_frames(&me, &track, ctx.clone());
    let tick = (!processor).then(|| {
        let (m, v) = (me.clone(), video.clone());
        Interval::new((1000 / settings.fps.clamp(1, 30)) as i32, move || {
            if v.ready_state() >= 2
                && let Ok(f) = VideoFrame::new_with_html_video_element(&v)
            {
                on_frame(&m, f, &ctx);
            }
        })
    });
    // a camera that goes away (unplugged, taken by another app) stops the page, loudly
    let m = me.clone();
    let on_ended = Closure::<dyn FnMut()>::new(move || m.borrow_mut().fail(Why::Gone));
    track.set_onended(Some(on_ended.as_ref().unchecked_ref()));
    let m = me.clone();
    let watchdog = Interval::new(5_000, move || {
        // timers in a hidden tab are slowed down: only a track processor keeps time there
        let hidden = util::window().document().is_some_and(|d| d.hidden());
        let mut st = m.borrow_mut();
        if (processor || !hidden) && mono() - st.last_frame > 15.0 {
            st.fail(Why::NoVideo);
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
    wasm_bindgen_futures::spawn_local(uploader(me.clone(), outbox, name, key, Speaker::new(), fresh));
    guard.0 = None;
    Ok(Running { _tick: tick, _watchdog: watchdog, _sensors: sensors, stream, me, wake, on_visible, _on_ended: on_ended, release })
}

/// Battery (where the browser tells: Chrome on Android) and heat (the Compute Pressure API,
/// where there is one), checked every 10 s. On battery or hot the camera saves power.
struct Sensors {
    _tick: Interval,
    pressure: Option<Pressure>,
}

impl Sensors {
    fn start(me: &Shared) -> Self {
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
                me.borrow_mut().set_power(p);
            })
        };
        let nav = util::window().navigator();
        if let Ok(f) = util::get(&nav, "getBattery").dyn_into::<js_sys::Function>()
            && let Ok(p) = f.call0(&nav)
        {
            let (battery, check) = (battery, check.clone());
            wasm_bindgen_futures::spawn_local(async move {
                if let Ok(b) = wait_any(p).await {
                    *battery.borrow_mut() = Some(b);
                    check();
                }
            });
        }
        Self { pressure: watch_pressure(hot), _tick: Interval::new(10_000, move || check()) }
    }
}

impl Drop for Sensors {
    fn drop(&mut self) {
        if let Some((obs, _)) = &self.pressure
            && let Ok(f) = util::get(obs, "disconnect").dyn_into::<js_sys::Function>()
        {
            let _ = f.call0(obs);
        }
    }
}

/// Follow the CPU's pressure ("serious" or "critical" counts as hot): the observer and its
/// callback, if this browser has the API.
/// The pressure observer and its callback (kept alive while the camera runs).
type Pressure = (JsValue, Closure<dyn FnMut(js_sys::Array)>);

fn watch_pressure(hot: Rc<Cell<bool>>) -> Option<Pressure> {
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
