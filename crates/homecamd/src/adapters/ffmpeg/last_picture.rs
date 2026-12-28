//! A picture of now, out of the last frames of a kept video.

use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::thread;

/// The kept video since its last keyframe: enough to make a picture of now.
#[derive(Default, Clone)]
pub(crate) struct Latest {
    pub(crate) frames: u32,
    pub(crate) data: Vec<u8>,
}

/// The last of these frames as a JPEG, at most 1920 wide.
pub(crate) fn picture(ffmpeg: &str, latest: Latest) -> Option<Vec<u8>> {
    let last = format!(
        "select='eq(n,{})',scale='min(1920,iw)':-2:out_range=full,format=yuv420p",
        latest.frames.checked_sub(1)?
    );
    let mut child = Command::new(ffmpeg)
        .args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-nostdin",
            "-filter_threads",
            "1",
            "-threads",
            "1",
            "-f",
            "h264",
            "-i",
            "pipe:0",
            "-vf",
            &last,
        ])
        .args([
            "-frames:v",
            "1",
            "-color_range",
            "pc",
            "-threads",
            "1",
            "-c:v",
            "mjpeg",
            "-q:v",
            "4",
            "-f",
            "mjpeg",
            "pipe:1",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let mut to = child.stdin.take()?;
    let mut out = child.stdout.take()?;
    // on its own: it takes them only as fast as it gives the picture
    let feed = thread::spawn(move || to.write_all(&latest.data).is_ok());
    let mut jpeg = vec![];
    let read = out.read_to_end(&mut jpeg);
    let _ = child.wait();
    let _ = feed.join();
    (read.is_ok() && !jpeg.is_empty()).then_some(jpeg)
}
