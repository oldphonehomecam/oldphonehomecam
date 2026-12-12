//! homecamd-camera: a webcam on this Linux machine as a homecam camera.

use std::env;
use std::sync::atomic::{AtomicBool, Ordering};

use homecamd::camera::{self, Config};

const USAGE: &str = "usage:
  homecamd-camera        records and sends to the home's agent. Environment: AGENT_URL
                         (http://host:port), CAM_NAME, INPUT_DEV (/dev/video0) and SIZE
                         (1920x1080), or INPUT_ARGS (ffmpeg's input arguments, with SIZE);
                         CAMERA_DIR (key and outbox; default ~/.local/share/homecam/camera)
  homecamd-camera id     prints this camera's id (to approve it on the watch page)";

static STOPPING: AtomicBool = AtomicBool::new(false);

extern "C" fn on_term(_: i32) {
    STOPPING.store(true, Ordering::SeqCst);
}

fn die(msg: &str) -> ! {
    eprintln!("homecamd-camera: {msg}");
    std::process::exit(2)
}

fn need(k: &str) -> String {
    env::var(k).unwrap_or_else(|_| die(&format!("{k} is not set\n\n{USAGE}")))
}

fn main() {
    let dir = env::var_os("CAMERA_DIR").map(Into::into).unwrap_or_else(camera::default_dir);
    match env::args().nth(1).as_deref() {
        Some("id") => match camcore::camera_id(&dir) {
            Ok(id) => println!("{id}"),
            Err(e) => die(&e),
        },
        None => {
            let size_arg = need("SIZE");
            let parsed = size_arg.split_once('x').and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?)));
            let Some(size) = parsed else { die(&format!("SIZE {size_arg}: expected WIDTHxHEIGHT")) };
            let input = match env::var("INPUT_ARGS") {
                Ok(a) => a.split_whitespace().map(String::from).collect(),
                Err(_) => ["-f", "v4l2", "-input_format", "mjpeg", "-video_size", &size_arg, "-framerate", "30", "-i", &need("INPUT_DEV")].map(String::from).to_vec(),
            };
            let c = Config { agent: need("AGENT_URL"), name: env::var("CAM_NAME").unwrap_or_else(|_| "Linux camera".into()), dir, input, size, ffmpeg: env::var("FFMPEG").unwrap_or_else(|_| "ffmpeg".into()) };
            unsafe {
                libc::signal(libc::SIGTERM, on_term as *const () as libc::sighandler_t);
                libc::signal(libc::SIGINT, on_term as *const () as libc::sighandler_t);
            }
            if let Err(e) = camera::run(c, &STOPPING) {
                die(&e);
            }
        }
        _ => die(USAGE),
    }
}
