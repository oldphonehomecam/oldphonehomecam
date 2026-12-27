//! The Linux camera (`homecamd-camera`): a webcam on any Linux machine, recording exactly like
//! the phones, through `camcore`, and connecting to its home's agent like them.
//!
//! ffmpeg reads the camera and gives two streams: H.264 at the rate and size the recording asks
//! for (Annex B on stdout; a keyframe every 2 s), and a JPEG twice a second (through a FIFO),
//! which is both the detector's frame and the picture the recording asks for. Times come from
//! frame counts, on one clock that keeps running when ffmpeg is restarted (a new size or rate,
//! or ffmpeg dying).
//!
//! A Raspberry Pi's own camera isn't a device ffmpeg can read: `rpicam-vid` reads it and hands its
//! frames to ffmpeg.

pub mod image;
pub mod mjpeg;
mod own;
mod pipe;
pub mod replay;
pub mod speaker;
mod ts;

use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStderr, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use camcore::Camera;
use proto::{CameraSettings, WifiLogin, WifiTrouble};

use crate::common::rtsp;
use own::{Latest, Own};
use pipe::Pipe;

pub struct Config {
    /// the agent, `http://host:port`
    pub agent: String,
    pub name: String,
    /// the camera's key, settings and outbox
    pub dir: PathBuf,
    pub input: Input,
    /// the input's size
    pub size: (u32, u32),
    pub ffmpeg: String,
}

/// Where the pictures come from.
pub enum Input {
    /// ffmpeg's input arguments (e.g. `-f v4l2 -input_format mjpeg -video_size 1920x1080 -i /dev/video0`)
    Ffmpeg(Vec<String>),
    /// a Raspberry Pi's own camera, through `rpicam-vid`
    PiCamera,
    /// a ready-made camera on the network
    Wifi(rtsp::Source),
}

/// `rpicam-vid`'s arguments: plain frames on its output, until it's stopped.
fn pi_camera((w, h): (u32, u32), fps: u32) -> Vec<String> {
    let (w, h, fps) = (w.to_string(), h.to_string(), fps.to_string());
    ["--nopreview", "--verbose=0", "--timeout", "0", "--codec", "yuv420", "--width", &w, "--height", &h, "--framerate", &fps, "--flush", "--output", "-"].map(String::from).to_vec()
}

/// ffmpeg's input arguments for those frames. Their times are when they come: the sensor's clock
/// isn't this computer's, and the difference would add up over days.
fn plain_frames((w, h): (u32, u32), fps: u32) -> Vec<String> {
    let (size, fps) = (format!("{w}x{h}"), fps.to_string());
    ["-use_wallclock_as_timestamps", "1", "-f", "rawvideo", "-pix_fmt", "yuv420p", "-video_size", &size, "-framerate", &fps, "-i", "pipe:0"].map(String::from).to_vec()
}

/// The H.264 encoder: ffmpeg's arguments before the input, the filter that hands frames to
/// it, and its own arguments.
struct Encoder {
    hw: Vec<String>,
    upload: &'static str,
    args: Vec<String>,
}

/// Whether ffmpeg's `h264_v4l2m2m` (a Raspberry Pi 4's encoder, and older ones') makes what a recording
/// needs: every frame, a keyframe every 2 s, and the headers with the first. Some systems list it
/// and it fails, or never answers.
fn v4l2_works(ffmpeg: &str) -> bool {
    let out = Command::new("timeout")
        .args(["15", ffmpeg, "-hide_banner", "-loglevel", "error", "-nostdin", "-f", "lavfi", "-i", "testsrc=size=1280x720:rate=15"])
        .args(["-frames:v", "60", "-vf", "format=yuv420p", "-c:v", "h264_v4l2m2m", "-b:v", "2500000", "-g", "30", "-bf", "0"])
        .args(["-bsf:v", "h264_metadata=aud=insert", "-f", "h264", "pipe:1"])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output();
    out.is_ok_and(|o| o.status.success() && whole(&o.stdout))
}

/// 60 frames at 15 a second, as `v4l2_works` asks for them.
fn whole(stream: &[u8]) -> bool {
    let (mut frames, mut keys, mut headed) = (0, 0, false);
    AuSplitter::default().push(stream, |au| {
        headed |= frames == 0 && has_nal(au, 7) && has_nal(au, 5);
        keys += u32::from(has_nal(au, 5));
        frames += 1;
    });
    // the splitter keeps the last one, which waits for a next
    headed && keys >= 2 && frames >= 59
}

/// The Intel GPU's encoder or the Raspberry Pi's where it works, else x264 (`ENCODER=software`: always).
fn encoder(ffmpeg: &str) -> Encoder {
    let s = |v: &[&str]| v.iter().map(ToString::to_string).collect::<Vec<_>>();
    let plain = |args: &[&str]| Encoder { hw: vec![], upload: "format=yuv420p", args: s(args) };
    let preset = std::env::var("ENCODER_PRESET").ok().filter(|p| matches!(p.as_str(), "ultrafast" | "superfast" | "veryfast" | "faster" | "fast")).unwrap_or_else(|| "superfast".into());
    // zerolatency drops x264's multi-frame lookahead buffer (~80 MB RAM and ~650 ms live latency saved)
    let software = plain(&["-c:v", "libx264", "-preset", &preset, "-tune", "zerolatency", "-sc_threshold", "0", "-threads", "2"]);
    if std::env::var("ENCODER").is_ok_and(|e| e == "software") {
        return software;
    }
    for e in std::fs::read_dir("/dev/dri").into_iter().flatten().flatten() {
        let node = e.file_name().to_string_lossy().into_owned();
        let intel = std::fs::read_to_string(format!("/sys/class/drm/{node}/device/vendor")).is_ok_and(|v| v.trim() == "0x8086");
        if !node.starts_with("renderD") || !intel {
            continue;
        }
        let hw = s(&["-init_hw_device", &format!("vaapi=va:/dev/dri/{node}"), "-filter_hw_device", "va"]);
        let ok = Command::new(ffmpeg)
            .args(["-hide_banner", "-loglevel", "error", "-nostdin"])
            .args(&hw)
            .args(["-f", "lavfi", "-i", "testsrc=size=320x240:rate=1", "-frames:v", "1", "-vf", "format=nv12,hwupload", "-c:v", "h264_vaapi", "-f", "null", "-"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success());
        if ok {
            return Encoder { hw, upload: "format=nv12,hwupload", args: s(&["-c:v", "h264_vaapi"]) };
        }
    }
    // the Pi's encoder is this device; its other video devices are its camera and its scaler
    if Path::new("/dev/video11").exists() && v4l2_works(ffmpeg) {
        return plain(&["-c:v", "h264_v4l2m2m"]);
    }
    software
}

/// The encoded size for at most `max_h` lines: the input's shape, even numbers.
pub fn out_size((w, h): (u32, u32), max_h: u32) -> (u32, u32) {
    let oh = h.min(max_h.max(2)) & !1;
    let ow = ((u64::from(w) * u64::from(oh) / u64::from(h.max(1))) as u32 + 1) & !1;
    (ow, oh)
}

/// Bits per second at a height (the architecture's H.264 targets).
const fn bitrate(h: u32) -> u32 {
    match h {
        1000.. => 4_000_000,
        700.. => 2_500_000,
        _ => 1_200_000,
    }
}

/// Cut an Annex B stream with access unit delimiters into access units.
#[derive(Default)]
pub struct AuSplitter {
    buf: Vec<u8>,
}

impl AuSplitter {
    pub fn push(&mut self, data: &[u8], mut on_au: impl FnMut(&[u8])) {
        self.buf.extend_from_slice(data);
        // at the delimiter's start code, with the leading zero of a 4-byte one
        let aud = |b: &[u8], from: usize| (from..b.len().saturating_sub(3)).find(|&i| b[i..i + 3] == [0, 0, 1] && b[i + 3] & 0x1f == 9).map(|i| if i > from && b[i - 1] == 0 { i - 1 } else { i });
        let Some(first) = aud(&self.buf, 0) else { return };
        let mut start = first;
        while let Some(next) = aud(&self.buf, start + 4) {
            on_au(&self.buf[start..next]);
            start = next;
        }
        self.buf.drain(..start);
    }
}

fn has_nal(au: &[u8], ty: u8) -> bool {
    au.windows(4).any(|x| x[..3] == [0, 0, 1] && x[3] & 0x1f == ty)
}

/// Annex B SPS/PPS NAL units from a keyframe access unit, for hardware encoders that don't repeat them.
fn extract_headers(au: &[u8]) -> Vec<u8> {
    let avc = media::annexb_to_avc(au);
    let (mut out, mut i) = (vec![], 0);
    while let Some(len) = avc.get(i..i + 4) {
        let n = 4 + u32::from_be_bytes([len[0], len[1], len[2], len[3]]) as usize;
        let Some(nal) = avc.get(i..i + n) else { break };
        if matches!(nal.get(4).map(|b| b & 0x1f), Some(7 | 8)) {
            out.extend_from_slice(&[0, 0, 0, 1]);
            out.extend_from_slice(&nal[4..]);
        }
        i += n;
    }
    out
}

/// One ffmpeg run at a (height, fps).
struct Run {
    child: Child,
    /// `rpicam-vid`, with a Pi's own camera
    feeder: Option<Child>,
    readers: Vec<thread::JoinHandle<()>>,
    encode: (u32, u32),
    /// where the pictures come through
    pipe: Arc<Pipe>,
}

/// What has come of a camera on the network since it was asked, and what ffmpeg said is wrong.
struct Seen {
    started: Instant,
    /// the last frame of video, and the last picture looked at
    last: Mutex<[Option<Instant>; 2]>,
    why: Mutex<Option<WifiTrouble>>,
}

impl Seen {
    fn new() -> Arc<Self> {
        Arc::new(Self { started: Instant::now(), last: Mutex::default(), why: Mutex::default() })
    }

    fn video(&self) {
        self.last.lock().expect("seen lock")[0] = Some(Instant::now());
    }

    fn picture(&self) {
        self.last.lock().expect("seen lock")[1] = Some(Instant::now());
        *self.why.lock().expect("why lock") = None;
    }

    fn wrong(&self, t: WifiTrouble) {
        *self.why.lock().expect("why lock") = Some(t);
    }

    /// Both have come.
    fn all(&self) -> bool {
        self.last.lock().expect("seen lock").iter().all(Option::is_some)
    }

    /// Why a camera gives nothing: `None` while it does, or while it's too early to say. `before`: what
    /// it was until now, unless ffmpeg knows better.
    fn trouble(&self, dead: bool, before: Option<WifiTrouble>) -> Option<WifiTrouble> {
        let late = self.last.lock().expect("seen lock").iter().any(|l| l.unwrap_or(self.started).elapsed() > QUIET);
        (dead || late).then(|| self.why.lock().expect("why lock").or(before).unwrap_or(WifiTrouble::NoVideo))
    }
}

/// What records now.
enum Running {
    /// ffmpeg makes the video
    Made(Run),
    /// a camera's own video is kept
    Kept(Own),
}

impl Running {
    fn ended(&mut self) -> bool {
        match self {
            Self::Made(r) => !matches!(r.child.try_wait(), Ok(None)),
            Self::Kept(o) => o.ended(),
        }
    }

    fn stop(self) {
        match self {
            Self::Made(r) => r.stop(),
            Self::Kept(o) => o.stop(),
        }
    }
}

/// A camera on the network that gave no picture for this long gives none.
const QUIET: Duration = Duration::from_secs(20);
/// After a wrong login: cameras lock out who tries too often.
const LOGIN_REST: Duration = Duration::from_secs(300);

impl Run {
    fn start(c: &Config, enc: &Encoder, cam: &Arc<Camera>, seen: &Arc<Seen>, encode: (u32, u32), t0_us: i64) -> Result<Self, String> {
        let (max_h, fps) = (encode.0, encode.1.clamp(1, 30));
        let (w, h) = out_size(c.size, max_h);
        let pipe = Arc::new(Pipe::new(&c.dir).map_err(|e| format!("no way for the pictures: {e}"))?);
        let rate = bitrate(h).to_string();
        let filter = format!("[0:v]split=2[v][p];[v]fps={fps},scale={w}:{h},{}[vo];[p]fps=2,scale={}:{}:flags=fast_bilinear,format=gray[po]", enc.upload, detect::W, detect::H);
        let (mut feeder, stdin, input) = match &c.input {
            Input::Ffmpeg(args) => (None, Stdio::null(), args.clone()),
            Input::Wifi(_) => (None, Stdio::piped(), rtsp::args(true).into_iter().map(String::from).collect()),
            Input::PiCamera => {
                let mut f = Command::new("rpicam-vid")
                    .args(pi_camera(c.size, fps))
                    .env("LIBCAMERA_LOG_LEVELS", "*:WARN")
                    .stdin(Stdio::null())
                    .stdout(Stdio::piped())
                    .spawn()
                    .map_err(|e| format!("cannot start rpicam-vid: {e}"))?;
                let frames = f.stdout.take().ok_or("no rpicam-vid output")?;
                (Some(f), frames.into(), plain_frames(c.size, fps))
            }
        };
        // few threads: ffmpeg takes one per core and keeps pictures for each, 500 MB on a big computer
        // where ~130 do the same work
        let child = Command::new(&c.ffmpeg)
            .args(["-hide_banner", "-loglevel", "warning", "-nostdin", "-filter_threads", "1", "-filter_complex_threads", "1"])
            .args(&enc.hw)
            .args(["-threads", "1"])
            .args(&input)
            .args(["-filter_complex", &filter])
            .args(["-map", "[vo]"])
            .args(&enc.args)
            .args(["-b:v", &rate, "-maxrate", &rate, "-g", &(fps * 2).to_string(), "-bf", "0"])
            .args(["-bsf:v", "h264_metadata=aud=insert", "-f", "h264", "pipe:1"])
            .args(["-map", "[po]", "-threads", "1", "-f", "rawvideo", "-y"])
            .arg(pipe.name())
            .stdin(stdin)
            .stdout(Stdio::piped())
            .stderr(if matches!(c.input, Input::Wifi(_)) { Stdio::piped() } else { Stdio::inherit() })
            .spawn();
        let mut child = match child {
            Ok(child) => child,
            Err(e) => {
                feeder.iter_mut().for_each(end);
                return Err(format!("cannot start {}: {e}", c.ffmpeg));
            }
        };
        let mut readers = vec![];
        if let Input::Wifi(source) = &c.input {
            let list = rtsp::list(&source.view, &source.login)?;
            // closed once written: ffmpeg then knows it's the whole list
            child.stdin.take().ok_or("no ffmpeg input")?.write_all(list.as_bytes()).map_err(|e| format!("ffmpeg: {e}"))?;
            let said = child.stderr.take().ok_or("no ffmpeg messages")?;
            readers.push(listen(said, &source.login, seen));
        }
        let latest = Arc::new(Mutex::new(Latest::default()));
        let mut video = child.stdout.take().ok_or("no ffmpeg output")?;
        let (v, keep) = (cam.clone(), latest.clone());
        readers.push(thread::spawn(move || read_video(&mut video, &v, &keep, (w, h), fps, t0_us)));
        let (p, sees, from, ffmpeg) = (cam.clone(), seen.clone(), pipe.clone(), c.ffmpeg.clone());
        readers.push(thread::spawn(move || read_gray(&from, &p, &sees, &latest, &ffmpeg, t0_us)));
        Ok(Self { child, feeder, readers, encode, pipe })
    }

    fn stop(mut self) {
        end(&mut self.child);
        self.feeder.iter_mut().for_each(end);
        // one that failed before its first picture never opened the pipe, and its reader waits for that
        self.pipe.let_go();
        for r in self.readers.drain(..) {
            let _ = r.join();
        }
    }
}

fn read_video(video: &mut impl Read, cam: &Camera, latest: &Mutex<Latest>, (w, h): (u32, u32), fps: u32, t0_us: i64) {
    let (mut split, mut buf, mut n, mut configured) = (AuSplitter::default(), vec![0u8; 1 << 16], 0i64, false);
    let mut sps_pps = Vec::new();
    while let Ok(k @ 1..) = video.read(&mut buf) {
        split.push(&buf[..k], |au| {
            let key = has_nal(au, 5);
            if !configured && has_nal(au, 7) {
                cam.config(au, w, h);
                sps_pps = extract_headers(au);
                configured = true;
            }
            cam.sample(t0_us + n * 1_000_000 / i64::from(fps), au, key);
            n += 1;
            let mut l = latest.lock().expect("latest lock");
            if key {
                *l = Latest::default();
                if !has_nal(au, 7) && !sps_pps.is_empty() {
                    l.data.extend_from_slice(&sps_pps);
                }
            }
            if key || l.frames > 0 {
                l.frames += 1;
                l.data.extend_from_slice(au);
            }
        });
    }
}

fn read_gray(from: &Pipe, cam: &Camera, sees: &Seen, latest: &Mutex<Latest>, ffmpeg: &str, t0_us: i64) {
    // blocks until ffmpeg opens it for writing
    let Ok(mut f) = from.read() else { return };
    let (mut gray, mut m) = (vec![0u8; detect::W * detect::H], 0i64);
    while f.read_exact(&mut gray).is_ok() {
        let t = t0_us + m * 500_000;
        m += 1;
        sees.video();
        sees.picture();
        let asks = cam.gray(t, &gray, detect::W, detect::H, detect::W);
        if asks.is_empty() {
            continue;
        }
        // out of the lock: making a JPEG happens only when a still or peak is asked for
        let last = latest.lock().expect("latest lock").clone();
        if let Some(jpeg) = own::picture(ffmpeg, last) {
            for ask in asks {
                cam.jpeg(ask, jpeg.clone());
            }
        }
    }
}

/// What ffmpeg says of a camera on the network: noted when it's what is wrong, and passed on without
/// the login.
fn listen(said: ChildStderr, login: &WifiLogin, seen: &Arc<Seen>) -> thread::JoinHandle<()> {
    let (login, seen) = (login.clone(), seen.clone());
    thread::spawn(move || {
        for line in BufReader::new(said).split(b'\n').map_while(Result::ok) {
            let line = String::from_utf8_lossy(&line);
            if let Some(t) = rtsp::trouble(&line) {
                seen.wrong(t);
            }
            eprintln!("{}", rtsp::hide(&line, &login));
        }
    })
}

fn end(p: &mut Child) {
    let _ = p.kill();
    let _ = p.wait();
}

fn status(cam: &Camera) -> serde_json::Value {
    serde_json::from_str(&cam.status()).unwrap_or_default()
}

fn encode_of(s: &serde_json::Value) -> Option<(u32, u32)> {
    Some((s["encode"][0].as_u64()? as u32, s["encode"][1].as_u64()? as u32))
}

/// Record until `stop` is set: the period open then ends where its chunks do.
pub fn run(c: &Config, stop: &AtomicBool) -> Result<(), String> {
    std::fs::create_dir_all(&c.dir).map_err(|e| format!("{}: {e}", c.dir.display()))?;
    let camcore::Found { site, name: home, .. } = camcore::discover(&c.agent)?;
    eprintln!("homecamd-camera: {} for {home} ({site}); camera {}", c.name, camcore::camera_id(&c.dir)?);
    let speaker = speaker::find();
    let cam = Arc::new(Camera::start(&c.dir, &c.agent, &site, &c.name, speaker.is_some())?);
    let quiet = Arc::new(AtomicBool::new(false));
    let voice = speaker.map(|s| {
        let (cam, quiet) = (cam.clone(), quiet.clone());
        thread::spawn(move || s.run(&cam, &quiet))
    });
    let mut asked = None::<Instant>;
    let enc = encoder(&c.ffmpeg);
    let clock = Instant::now();
    let now_us = move || clock.elapsed().as_micros() as i64;
    let mut run: Option<Running> = None;
    let mut seen = Seen::new();
    let mut retry_at = Instant::now();
    let mut said = String::new();
    // a camera on the network: what's wrong with it, for the agent that runs this
    let wifi = if let Input::Wifi(s) = &c.input { Some(s) } else { None };
    let mut trouble = None;
    // whose own video can't be kept
    let mut unfit = false;
    while !stop.load(Ordering::Relaxed) {
        // in a home with several computers another one may take over: then it sends there
        if asked.is_none_or(|t| t.elapsed() > Duration::from_secs(60)) {
            asked = Some(Instant::now());
            if let Ok(others) = camcore::computers(&c.agent) {
                cam.set_agent(&std::iter::once(c.agent.clone()).chain(others).collect::<Vec<_>>().join(" "));
            }
        }
        let s = status(&cam);
        let line = format!("{} · {} periods · waiting to send: {}", s["link"].as_str().unwrap_or(""), s["periods"], s["outbox"][0]);
        if line != said {
            eprintln!("homecamd-camera: {line}");
            said = line;
        }
        let want = encode_of(&s).unwrap_or((1080, 15));
        let recording = s["recording"].as_bool().unwrap_or(false);
        let mut dead = run.as_mut().is_some_and(Running::ended);
        if run.is_some() && wifi.is_some() {
            let now = Some(seen.trouble(dead, trouble.flatten()));
            // it's there again only once it gave something
            let sure = now != Some(None) || seen.all();
            if sure && now != trouble {
                trouble = now;
                // an agent that is gone doesn't listen
                let _ = writeln!(std::io::stdout(), "{}", serde_json::to_string(&now).expect("a word"));
            }
            dead |= now != Some(None);
        }
        if let Some(why) = run.as_ref().and_then(|r| if let Running::Kept(o) = r { o.unfit() } else { None }) {
            if !unfit {
                eprintln!("homecamd-camera: its own video can't be kept ({why}): making it again, which takes more work");
            }
            unfit = true;
        }
        // its own, unless the owner wants it smaller
        let own = wifi.filter(|s| !unfit && (want.0 >= CameraSettings::default().max_height || want.0 >= s.size.1));
        let change = run.as_ref().is_some_and(|r| match r {
            Running::Made(r) => own.is_some() || r.encode != want,
            Running::Kept(_) => own.is_none(),
        }) && !recording;
        if dead || change {
            if dead {
                let rest = if trouble == Some(Some(WifiTrouble::Login)) { LOGIN_REST } else { Duration::from_secs(5) };
                eprintln!("homecamd-camera: ffmpeg stopped; starting it again in {} s", rest.as_secs());
                retry_at = Instant::now() + rest;
            }
            if let Some(r) = run.take() {
                r.stop();
            }
        }
        if run.is_none() && Instant::now() >= retry_at {
            seen = Seen::new();
            let started = match own {
                Some(s) => Own::start(&c.ffmpeg, &c.dir, s, &cam, &seen, now_us).map(Running::Kept),
                None => Run::start(c, &enc, &cam, &seen, want, now_us()).map(Running::Made),
            };
            match started {
                Ok(r) => run = Some(r),
                Err(e) => {
                    eprintln!("homecamd-camera: {e}; trying again in 10 s");
                    retry_at = Instant::now() + Duration::from_secs(10);
                }
            }
        }
        thread::sleep(Duration::from_millis(500));
    }
    if let Some(r) = run.take() {
        r.stop();
    }
    quiet.store(true, Ordering::Relaxed);
    if let Some(v) = voice {
        let _ = v.join();
    }
    match Arc::try_unwrap(cam) {
        Ok(cam) => cam.stop(),
        Err(_) => return Err("the camera is still in use".into()),
    }
    Ok(())
}

/// The default folder for the camera's key and outbox.
pub fn default_dir() -> PathBuf {
    if let Some(data) = std::env::var_os("LOCALAPPDATA").filter(|_| cfg!(windows)) {
        return Path::new(&data).join("Old Phone Home Cam").join("camera");
    }
    let data = std::env::var_os("XDG_DATA_HOME").map_or_else(|| Path::new(&std::env::var_os("HOME").unwrap_or_default()).join(".local/share"), PathBuf::from);
    data.join("homecam/camera")
}

const CAMERA_USAGE: &str = "usage:
  homecamd-camera        records and sends to the home's agent. Environment: AGENT_URL
                         (http://host:port), CAM_NAME, INPUT_DEV (/dev/video0, a webcam's name on
                         Windows, or rpicam: a Raspberry Pi's own camera) and SIZE (1920x1080), or INPUT_ARGS
                         (ffmpeg's input arguments, with SIZE); ENCODER=software (never the
                         graphics chip's encoder); ENCODER_PRESET=superfast|ultrafast|veryfast;
                         or WIFI_CAMERA (a file with a camera on the network, as the agent writes it);
                         SPEAKER=off (the owner can't talk through it);
                         CAMERA_DIR (key and outbox; default ~/.local/share/homecam/camera)
  homecamd-camera id     prints this camera's id (to approve it on the watch page)
  homecamd-camera replay [--from DATE] [--to DATE] <recordings dir> <out dir>
                         runs recorded files (dated names) through the recording, as if
                         this camera saw them; writes the periods to <out dir>/periods.csv";

static STOPPING: AtomicBool = AtomicBool::new(false);

#[cfg(unix)]
extern "C" fn on_term(_: i32) {
    STOPPING.store(true, Ordering::SeqCst);
}

/// Command-line entrypoint for the `camera` role (invoked by `homecamd-camera` and `homecamd camera`).
pub fn cli_main(args: &[String]) {
    use crate::common::cli::{die, end_with_parent, need_env};
    let dir = std::env::var_os("CAMERA_DIR").map_or_else(default_dir, Into::into);
    match args.first().map(String::as_str) {
        Some("replay") => cli_replay(&args[1..]),
        Some("id") => match camcore::camera_id(&dir) {
            Ok(id) => println!("{id}"),
            Err(e) => die(&e),
        },
        None => {
            let (input, size) = match std::env::var_os("WIFI_CAMERA") {
                Some(file) => {
                    let s = rtsp::Source::load(Path::new(&file)).unwrap_or_else(|e| die(&e));
                    let size = s.size;
                    (Input::Wifi(s), size)
                }
                None => cli_here(),
            };
            let c = Config {
                agent: need_env("AGENT_URL", CAMERA_USAGE),
                name: std::env::var("CAM_NAME").unwrap_or_else(|_| "Linux camera".into()),
                dir,
                input,
                size,
                ffmpeg: std::env::var("FFMPEG").unwrap_or_else(|_| "ffmpeg".into()),
            };
            end_with_parent(|| STOPPING.store(true, Ordering::SeqCst));
            // SAFETY: the handler only stores to an atomic, which is signal-safe
            #[cfg(unix)]
            unsafe {
                libc::signal(libc::SIGTERM, on_term as *const () as libc::sighandler_t);
                libc::signal(libc::SIGINT, on_term as *const () as libc::sighandler_t);
            }
            if let Err(e) = run(&c, &STOPPING) {
                die(&e);
            }
        }
        _ => die(CAMERA_USAGE),
    }
}

fn cli_here() -> (Input, (u32, u32)) {
    use crate::common::cli::{die, need_env};
    let size_arg = need_env("SIZE", CAMERA_USAGE);
    let parsed = size_arg.split_once('x').and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?)));
    let Some(size) = parsed else { die(&format!("SIZE {size_arg}: expected WIDTHxHEIGHT")) };
    let input = match std::env::var("INPUT_ARGS") {
        Ok(a) => Input::Ffmpeg(a.split_whitespace().map(String::from).collect()),
        Err(_) => match need_env("INPUT_DEV", CAMERA_USAGE).as_str() {
            "rpicam" => Input::PiCamera,
            dev if cfg!(windows) => {
                Input::Ffmpeg(["-f", "dshow", "-rtbufsize", "64M", "-vcodec", "mjpeg", "-video_size", &size_arg, "-framerate", "30", "-i", &format!("video={dev}")].map(String::from).to_vec())
            }
            dev => Input::Ffmpeg(["-f", "v4l2", "-input_format", "mjpeg", "-video_size", &size_arg, "-framerate", "30", "-i", dev].map(String::from).to_vec()),
        },
    };
    (input, size)
}

fn cli_replay(args: &[String]) {
    use crate::common::cli::die;
    let (mut from, mut to, mut pos) = (String::new(), String::new(), vec![]);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--from" => from = it.next().cloned().unwrap_or_default(),
            "--to" => to = it.next().cloned().unwrap_or_default(),
            _ => pos.push(PathBuf::from(a)),
        }
    }
    let [dir, out] = &pos[..] else { die(CAMERA_USAGE) };
    let mut files: Vec<(PathBuf, f64)> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| die(&format!("{}: {e}", dir.display())))
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| Path::new(n).extension().is_some_and(|e| e.eq_ignore_ascii_case("mp4")) && !n.contains(".live.") && n.as_str() >= from.as_str() && (to.is_empty() || n.as_str() < to.as_str()))
        .filter_map(|n| Some((dir.join(&n), store::clock::name_time(&n)?)))
        .collect();
    files.sort_by(|a, b| a.1.total_cmp(&b.1));
    match replay::replay(&files, out, &std::env::var("FFMPEG").unwrap_or_else(|_| "ffmpeg".into())) {
        Ok(n) => eprintln!("homecamd-camera: {} files, {n} periods", files.len()),
        Err(e) => die(&e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_keep_the_shape() {
        assert_eq!(out_size((1920, 1080), 720), (1280, 720));
        assert_eq!(out_size((1920, 1080), 1080), (1920, 1080));
        assert_eq!(out_size((1280, 720), 1080), (1280, 720));
        assert_eq!(out_size((640, 480), 360), (480, 360));
    }

    /// `frames` access units, the ones in `keys` with a keyframe, the first with the headers.
    fn stream(frames: usize, keys: &[usize], headers: bool) -> Vec<u8> {
        let mut out = vec![];
        for n in 0..=frames {
            out.extend([0, 0, 0, 1, 9, 0xf0]);
            if n == 0 && headers {
                out.extend([0, 0, 1, 0x67, 1]);
            }
            out.extend([0, 0, 1, if keys.contains(&n) { 0x65 } else { 0x41 }, 1]);
        }
        out
    }

    #[test]
    fn an_encoder_that_loses_something_is_not_used() {
        assert!(whole(&stream(59, &[0, 30], true)));
        assert!(!whole(&stream(59, &[0], true)), "one keyframe only");
        assert!(!whole(&stream(59, &[0, 30], false)), "no headers");
        assert!(!whole(&stream(40, &[0, 30], true)), "frames missing");
        assert!(!whole(&[]));
    }

    #[test]
    fn access_units_split_at_delimiters() {
        let aud = [0, 0, 0, 1, 9, 0xf0];
        let mut s = AuSplitter::default();
        let mut got = vec![];
        let mut stream = vec![];
        for n in 0..3u8 {
            stream.extend_from_slice(&aud);
            stream.extend_from_slice(&[0, 0, 1, 0x65, n]);
        }
        for part in stream.chunks(4) {
            s.push(part, |au| got.push(au.to_vec()));
        }
        assert_eq!(got.len(), 2, "the last one waits for the next delimiter");
        assert!(got[0].starts_with(&aud) && got[0].ends_with(&[0x65, 0]) && got[1].ends_with(&[0x65, 1]));
        assert!(got.iter().all(|au| has_nal(au, 9) && has_nal(au, 5)));
    }
}
