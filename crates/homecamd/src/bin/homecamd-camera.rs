//! homecamd-camera: a webcam on this Linux machine as a homecam camera.

use std::env;
use std::sync::atomic::{AtomicBool, Ordering};

use std::path::{Path, PathBuf};

use homecamd::camera::{self, Config, Input};
use homecamd::common::cli::{die, end_with_parent, need_env};
use homecamd::common::rtsp::Source;
use store::clock;

const USAGE: &str = "usage:
  homecamd-camera        records and sends to the home's agent. Environment: AGENT_URL
                         (http://host:port), CAM_NAME, INPUT_DEV (/dev/video0, a webcam's name on
                         Windows, or rpicam: a Raspberry Pi's own camera) and SIZE (1920x1080), or INPUT_ARGS
                         (ffmpeg's input arguments, with SIZE); ENCODER=software (never the
                         graphics chip's encoder); or WIFI_CAMERA (a file with a camera on the
                         network, as the agent writes it: what's wrong with it goes to the output);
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

fn need(k: &str) -> String {
    need_env(k, USAGE)
}

fn main() {
    let dir = env::var_os("CAMERA_DIR").map_or_else(camera::default_dir, Into::into);
    match env::args().nth(1).as_deref() {
        Some("replay") => replay(&env::args().skip(2).collect::<Vec<_>>()),
        Some("id") => match camcore::camera_id(&dir) {
            Ok(id) => println!("{id}"),
            Err(e) => die(&e),
        },
        None => {
            let (input, size) = match env::var_os("WIFI_CAMERA") {
                Some(file) => {
                    let s = Source::load(Path::new(&file)).unwrap_or_else(|e| die(&e));
                    let size = s.size;
                    (Input::Wifi(s), size)
                }
                None => here(),
            };
            let c = Config {
                agent: need("AGENT_URL"),
                name: env::var("CAM_NAME").unwrap_or_else(|_| "Linux camera".into()),
                dir,
                input,
                size,
                ffmpeg: env::var("FFMPEG").unwrap_or_else(|_| "ffmpeg".into()),
            };
            end_with_parent(|| STOPPING.store(true, Ordering::SeqCst));
            // SAFETY: the handler only stores to an atomic, which is signal-safe
            #[cfg(unix)]
            unsafe {
                libc::signal(libc::SIGTERM, on_term as *const () as libc::sighandler_t);
                libc::signal(libc::SIGINT, on_term as *const () as libc::sighandler_t);
            }
            if let Err(e) = camera::run(&c, &STOPPING) {
                die(&e);
            }
        }
        _ => die(USAGE),
    }
}

/// A camera on this computer, and its size.
fn here() -> (Input, (u32, u32)) {
    let size_arg = need("SIZE");
    let parsed = size_arg.split_once('x').and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?)));
    let Some(size) = parsed else { die(&format!("SIZE {size_arg}: expected WIDTHxHEIGHT")) };
    let input = match env::var("INPUT_ARGS") {
        Ok(a) => Input::Ffmpeg(a.split_whitespace().map(String::from).collect()),
        Err(_) => match need("INPUT_DEV").as_str() {
            "rpicam" => Input::PiCamera,
            // Windows names its webcams
            dev if cfg!(windows) => {
                Input::Ffmpeg(["-f", "dshow", "-rtbufsize", "64M", "-vcodec", "mjpeg", "-video_size", &size_arg, "-framerate", "30", "-i", &format!("video={dev}")].map(String::from).to_vec())
            }
            dev => Input::Ffmpeg(["-f", "v4l2", "-input_format", "mjpeg", "-video_size", &size_arg, "-framerate", "30", "-i", dev].map(String::from).to_vec()),
        },
    };
    (input, size)
}

fn replay(args: &[String]) {
    let (mut from, mut to, mut pos) = (String::new(), String::new(), vec![]);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--from" => from = it.next().cloned().unwrap_or_default(),
            "--to" => to = it.next().cloned().unwrap_or_default(),
            _ => pos.push(PathBuf::from(a)),
        }
    }
    let [dir, out] = &pos[..] else { die(USAGE) };
    let mut files: Vec<(PathBuf, f64)> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| die(&format!("{}: {e}", dir.display())))
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| Path::new(n).extension().is_some_and(|e| e.eq_ignore_ascii_case("mp4")) && !n.contains(".live.") && n.as_str() >= from.as_str() && (to.is_empty() || n.as_str() < to.as_str()))
        .filter_map(|n| Some((dir.join(&n), clock::name_time(&n)?)))
        .collect();
    files.sort_by(|a, b| a.1.total_cmp(&b.1));
    match camera::replay::replay(&files, out, &env::var("FFMPEG").unwrap_or_else(|_| "ffmpeg".into())) {
        Ok(n) => eprintln!("homecamd-camera: {} files, {n} periods", files.len()),
        Err(e) => die(&e),
    }
}
