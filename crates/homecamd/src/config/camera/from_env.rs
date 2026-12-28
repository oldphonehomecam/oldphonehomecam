//! The settings of a camera on this computer, read from its environment when it starts.

use std::path::{Path, PathBuf};

use shared::command_line::{die, need_env};

use crate::config::camera::settings::{Config, Input};
use crate::config::camera::usage::CAMERA_USAGE;
use crate::config::ffmpeg::ffmpeg;
use crate::models::rtsp::source::Source;

impl Config {
    /// `dir`: the camera's folder.
    pub(crate) fn from_env(dir: PathBuf) -> Self {
        let (input, size) = match std::env::var_os("WIFI_CAMERA") {
            Some(file) => {
                let s = Source::load(Path::new(&file)).unwrap_or_else(|e| die(&e));
                let size = s.size;
                (Input::Wifi(s), size)
            }
            None => cli_here(),
        };
        Self {
            computer: need_env("COMPUTER_URL", CAMERA_USAGE),
            name: std::env::var("CAMERA_NAME").unwrap_or_else(|_| "Linux camera".into()),
            dir,
            input,
            size,
            ffmpeg: ffmpeg(),
        }
    }
}

/// The folder of the camera's key, settings and outbox.
pub(crate) fn camera_dir() -> PathBuf {
    std::env::var_os("CAMERA_DIR").map_or_else(default_dir, Into::into)
}

/// The default folder for the camera's key and outbox.
fn default_dir() -> PathBuf {
    if let Some(data) = std::env::var_os("LOCALAPPDATA").filter(|_| cfg!(windows)) {
        return Path::new(&data).join("Old Phone Home Cam").join("camera");
    }
    let data = std::env::var_os("XDG_DATA_HOME").map_or_else(
        || Path::new(&std::env::var_os("HOME").unwrap_or_default()).join(".local/share"),
        PathBuf::from,
    );
    data.join("homecam/camera")
}

/// This computer's own camera: what reads it, and the size of its pictures.
fn cli_here() -> (Input, (u32, u32)) {
    let size_arg = need_env("SIZE", CAMERA_USAGE);
    let parsed = size_arg
        .split_once('x')
        .and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?)));
    let Some(size) = parsed else {
        die(&format!("SIZE {size_arg}: expected WIDTHxHEIGHT"))
    };
    let input = match std::env::var("INPUT_ARGS") {
        Ok(a) => Input::Ffmpeg(a.split_whitespace().map(String::from).collect()),
        Err(_) => match need_env("INPUT_DEV", CAMERA_USAGE).as_str() {
            "rpicam" => Input::PiCamera,
            dev if cfg!(windows) => Input::Ffmpeg(
                [
                    "-f",
                    "dshow",
                    "-rtbufsize",
                    "64M",
                    "-vcodec",
                    "mjpeg",
                    "-video_size",
                    &size_arg,
                    "-framerate",
                    "30",
                    "-i",
                    &format!("video={dev}"),
                ]
                .map(String::from)
                .to_vec(),
            ),
            dev => Input::Ffmpeg(
                [
                    "-f",
                    "v4l2",
                    "-input_format",
                    "mjpeg",
                    "-video_size",
                    &size_arg,
                    "-framerate",
                    "30",
                    "-i",
                    dev,
                ]
                .map(String::from)
                .to_vec(),
            ),
        },
    };
    (input, size)
}
