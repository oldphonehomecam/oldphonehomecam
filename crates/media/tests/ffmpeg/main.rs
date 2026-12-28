//! Checks the writer and the splitter against ffmpeg (skipped when ffmpeg is not installed).

use std::process::Command;

mod h264;
mod splits;
mod writes;

pub(crate) fn ffmpeg(args: &[&str]) -> Option<Vec<u8>> {
    let out = Command::new("ffmpeg")
        .args(["-v", "error", "-nostdin"])
        .args(args)
        .output()
        .ok()?;
    assert!(
        out.status.success(),
        "ffmpeg failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    Some(out.stdout)
}
