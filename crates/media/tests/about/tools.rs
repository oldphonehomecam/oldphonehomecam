//! ffmpeg and ffprobe, run on a test's files, and a folder of the test's own.

use std::path::PathBuf;
use std::process::Command;

/// What `program` writes; it must succeed and say nothing wrong. None when it isn't installed.
pub fn run(program: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(program).args(["-v", "error"]).args(args).output().ok()?;
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success() && err.is_empty(), "{program} {args:?}: {err}");
    Some(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// A folder of this test's own, removed at the end.
pub struct Dir(PathBuf);

impl Dir {
    pub fn new(name: &str) -> Self {
        let d = std::env::temp_dir().join(format!("homecam-about-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        Self(d)
    }
    pub fn file(&self, name: &str) -> String {
        self.0.join(name).to_string_lossy().into_owned()
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Every stream's packets, by hash.
pub fn pictures(file: &str) -> String {
    run(
        "ffmpeg",
        &[
            "-nostdin",
            "-i",
            file,
            "-map",
            "0",
            "-c",
            "copy",
            "-f",
            "streamhash",
            "-",
        ],
    )
    .unwrap()
}

/// Makes a test video at `to` with ffmpeg's `more` arguments; false when there is no ffmpeg.
pub fn source(to: &str, more: &[&str]) -> bool {
    let mut args = vec![
        "-nostdin",
        "-y",
        "-f",
        "lavfi",
        "-i",
        "testsrc=size=320x240:rate=10:duration=6",
    ];
    args.extend(more);
    args.push(to);
    run("ffmpeg", &args).is_some()
}
