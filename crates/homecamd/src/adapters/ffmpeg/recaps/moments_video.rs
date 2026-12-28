//! The day's video: its best moments.

use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use shared::Error;

use crate::adapters::ffmpeg::recaps::draw::{encode, ffmpeg, VIDEO_S};
use crate::adapters::ffmpeg::recaps::fonts::Fonts;
use crate::models::recaps::scenes::Moment;

pub(crate) const MAX_SPEED: f64 = 3.0;

/// The video: the busiest seconds of each moment, sped up as needed, about 10 s in all. Each moment is
/// cut on its own (one decoder at a time keeps memory low), then they are joined and encoded once.
pub(crate) fn video(work: &Path, f: &Fonts, moments: &[Moment]) -> Result<Vec<u8>, Error> {
    let bold = &f.bold;
    let per = VIDEO_S / moments.len() as f64;
    let mut list = String::new();
    for (i, c) in moments.iter().enumerate() {
        let window = c.secs.min(per * MAX_SPEED);
        let speed = (window / per).max(1.0);
        let start = (c.peak_s - window / 2.0).clamp(0.0, (c.secs - window).max(0.0));
        let label = if speed > 1.05 {
            format!("{}  ×{}", c.label, format!("{speed:.1}").trim_end_matches(".0"))
        } else {
            c.label.clone()
        };
        fs::write(work.join(format!("moment{i}.txt")), label)?;
        // time from frame numbers: the moment own timestamps can't be trusted to start at zero
        let fps_src = c.frames as f64 / c.secs.max(0.1);
        let g = format!(
            "[0:v]setpts=N/{fps_src:.4}/TB,trim=start={start:.2}:duration={window:.2},setpts=(PTS-STARTPTS)/{speed:.3},fps=15,\
             scale=1280:720:force_original_aspect_ratio=decrease,pad=1280:720:(ow-iw)/2:(oh-ih)/2,setsar=1,\
             drawtext={bold}:textfile=moment{i}.txt:fontsize=40:fontcolor=white:box=1:boxcolor=black@0.6:boxborderw=12:x=w-tw-30:y=h-th-30,\
             fade=t=in:st=0:d=0.2,fade=t=out:st={:.2}:d=0.2,trim=duration={per:.2}[out]",
            per - 0.2
        );
        // nearly lossless and quick to write; encoded for real once, below
        let part = format!("part{i}.mkv");
        ffmpeg(
            work,
            &[
                "-threads",
                "2",
                "-i",
                &c.file,
                "-filter_complex",
                &g,
                "-map",
                "[out]",
                "-c:v",
                "mjpeg",
                "-q:v",
                "2",
                "-threads",
                "2",
                &part,
            ]
            .map(String::from),
        )?;
        let _ = writeln!(list, "file '{part}'");
    }
    fs::write(work.join("parts.txt"), list)?;
    encode(work, "parts.txt", "[0:v]null[out]")
}
