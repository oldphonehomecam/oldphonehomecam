//! The ffmpeg command that makes a camera's video: where its frames come from, and the video and the small
//! pictures it writes.

use std::process::{Child, Command, Stdio};

use crate::actions::camera::ffmpeg_args::{look_filter, QUIET};
use crate::adapters::ffmpeg::encoder::Encoder;
use crate::adapters::ffmpeg::pi_camera::{pi_camera, plain_frames};
use crate::config::camera::settings::{Config, Input};
use crate::models::picture_size::bitrate;
use crate::models::rtsp::address;

/// Where ffmpeg reads the camera: `rpicam-vid` feeding it with a Pi's own camera, what goes to its input,
/// and its input arguments.
pub(crate) type Feed = (Option<Child>, Stdio, Vec<String>);

/// Starts what feeds ffmpeg, if anything does, and says what ffmpeg reads.
pub(crate) fn feed(c: &Config, fps: u32) -> Result<Feed, String> {
    Ok(match &c.input {
        Input::Ffmpeg(args) => (None, Stdio::null(), args.clone()),
        // the camera's addresses come on its input
        Input::Wifi(_) => (
            None,
            Stdio::piped(),
            address::args(true).into_iter().map(String::from).collect(),
        ),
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
    })
}

/// ffmpeg making H.264 of `size` at `fps` on stdout, and the small gray pictures into `pictures`.
pub(crate) fn make(
    c: &Config,
    enc: &Encoder,
    (stdin, input): (Stdio, &[String]),
    (w, h): (u32, u32),
    fps: u32,
    pictures: String,
) -> Command {
    let rate = bitrate(h).to_string();
    let filter = format!(
        "[0:v]split=2[v][p];[v]fps={fps},scale={w}:{h},{}[vo];[p]{}[po]",
        enc.upload,
        look_filter()
    );
    let mut ffmpeg = Command::new(&c.ffmpeg);
    ffmpeg
        .args(QUIET)
        .args(&enc.hw)
        .args(["-threads", "1"])
        .args(input)
        .args(["-filter_complex", &filter])
        .args(["-map", "[vo]"])
        .args(&enc.args)
        .args([
            "-b:v",
            &rate,
            "-maxrate",
            &rate,
            "-g",
            &(fps * 2).to_string(),
            "-bf",
            "0",
        ])
        .args(["-bsf:v", "h264_metadata=aud=insert", "-f", "h264", "pipe:1"])
        .args(["-map", "[po]", "-threads", "1", "-f", "rawvideo", "-y"])
        .arg(pictures)
        .stdin(stdin)
        .stdout(Stdio::piped())
        .stderr(if matches!(c.input, Input::Wifi(_)) {
            Stdio::piped()
        } else {
            Stdio::inherit()
        });
    ffmpeg
}
