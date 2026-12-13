//! `homecamd-camera replay`: recorded files through the recording core, as if a camera were
//! watching them, to check detection against footage checked by eye (`eval/`). Writes the
//! periods found to `<out>/periods.csv`: `start,end,kind`, seconds on the files' clock.

use std::fmt::Write as _;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use camcore::{Out, Rec};
use proto::{Between, CameraSettings, Kind, Ms, Period, Piece};

/// Keeps the closed period records; the rest is not needed to score.
struct Periods {
    base_ms: Ms,
    found: Vec<Period>,
}

impl Out for Periods {
    fn put(&mut self, p: &Piece, bytes: &[u8]) {
        if p.kind == Kind::Period {
            if let Ok(r) = serde_json::from_slice::<Period>(bytes) {
                if !r.open {
                    self.found.push(r);
                }
            }
        }
    }
    fn remove(&mut self, _: &Piece) {}
    fn open(&mut self, _: Option<&Period>) {}
    fn live(&mut self, _: Vec<u8>) {}
    fn live_backlog(&self) -> usize {
        0
    }
    fn now_ms(&self) -> Ms {
        self.base_ms
    }
}

/// Replay `files` (each with its start, seconds, from its name) into `out`; returns how many
/// periods were found.
pub fn replay(files: &[(PathBuf, f64)], out: &Path, ffmpeg: &str) -> Result<usize, String> {
    let Some(&(_, first)) = files.first() else { return Err("no recordings to replay".into()) };
    let settings = CameraSettings { between: Between::Nothing, ..Default::default() };
    let mut rec = Rec::new("replay", "replay", settings, Periods { base_ms: (first * 1000.0) as Ms, found: vec![] });
    let size = detect::W * detect::H;
    for (file, t) in files {
        let mut child = Command::new(ffmpeg)
            .args(["-v", "error", "-nostdin", "-i"])
            .arg(file)
            .args(["-vf", &format!("fps=2,scale={}:{},format=gray", detect::W, detect::H), "-f", "rawvideo", "pipe:1"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|e| format!("cannot start {ffmpeg}: {e}"))?;
        let mut stdout = child.stdout.take().ok_or("no ffmpeg output")?;
        let (mut frame, mut m) = (vec![0u8; size], 0i64);
        let start_us = ((t - first) * 1e6) as i64;
        while stdout.read_exact(&mut frame).is_ok() {
            rec.gray(start_us + m * 500_000, &frame, detect::W, detect::H, detect::W);
            m += 1;
        }
        let _ = child.wait();
    }
    rec.stop();
    std::fs::create_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    let mut csv = String::from("start,end,kind\n");
    for p in &rec.out.found {
        let _ = writeln!(csv, "{:.1},{:.1},{}", p.start as f64 / 1000.0, p.end as f64 / 1000.0, p.kind);
    }
    std::fs::write(out.join("periods.csv"), csv).map_err(|e| format!("{}: {e}", out.display()))?;
    Ok(rec.out.found.len())
}
