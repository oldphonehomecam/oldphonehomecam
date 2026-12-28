//! The settings of a camera on this computer.

use std::path::PathBuf;

use crate::models::rtsp::source::Source;

pub struct Config {
    /// the home computer, `http://host:port`
    pub computer: String,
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
    Wifi(Source),
}
