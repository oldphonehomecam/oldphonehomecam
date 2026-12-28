//! Drawing is done by ffmpeg (already needed for moments): no image or font code here.

use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};

use shared::Error;

use crate::config;

pub(crate) const VIDEO_S: f64 = 10.0;

pub(crate) fn ffmpeg(work: &Path, args: &[String]) -> Result<(), Error> {
    let out = Command::new(config::ffmpeg::ffmpeg())
        .current_dir(work)
        .args(["-v", "error", "-nostdin", "-y", "-filter_complex_threads", "1"])
        .args(args)
        .stdin(Stdio::null())
        .output()?;
    if !out.status.success() {
        return Err(format!(
            "ffmpeg: {}",
            String::from_utf8_lossy(&out.stderr).lines().last().unwrap_or("failed")
        )
        .into());
    }
    Ok(())
}

/// Encodes a concat list through a filtergraph ending in `[out]`, with the day's picture (already
/// in `work`) as the file's cover, so players and file lists show it as the picture.
pub(crate) fn encode(work: &Path, list: &str, graph: &str) -> Result<Vec<u8>, Error> {
    #[rustfmt::skip]
    let args = ["-threads", "1", "-f", "concat", "-safe", "0", "-i", list, "-i", "recap.jpg",
        "-filter_complex", graph, "-map", "[out]", "-map", "1:v",
        "-c:v:0", "libx264", "-preset", "medium", "-crf", "25", "-pix_fmt:v:0", "yuv420p",
        // x264's default look-ahead holds ~40 frames: 280 MB at 720p; 10 halves it at the same size
        "-threads", "2", "-x264-params", "rc-lookahead=10:sync-lookahead=0",
        "-c:v:1", "copy", "-disposition:v:1", "attached_pic", "-movflags", "+faststart", "recap.mp4"].map(String::from);
    ffmpeg(work, &args)?;
    Ok(fs::read(work.join("recap.mp4"))?)
}
