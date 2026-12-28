//! A quiet day's video: a time-lapse of its stills.

use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use shared::Error;

use crate::adapters::ffmpeg::recaps::draw::{encode, VIDEO_S};
use crate::adapters::ffmpeg::recaps::fonts::Fonts;

/// A quiet day's video: its stills, evenly picked, as a 10 s time-lapse.
pub(crate) fn timelapse(work: &Path, f: &Fonts, files: &[String], label: &str) -> Result<Vec<u8>, Error> {
    let bold = &f.bold;
    let mut list = String::new();
    let each = VIDEO_S / files.len() as f64;
    for f in files {
        let _ = writeln!(list, "file '{f}'\nduration {each:.4}");
    }
    // the concat demuxer needs the last file again to honor its duration
    if let Some(last) = files.last() {
        let _ = writeln!(list, "file '{last}'");
    }
    fs::write(work.join("stills.txt"), list)?;
    fs::write(work.join("lapse.txt"), label)?;
    let g = format!(
        "[0:v]scale=1280:720:force_original_aspect_ratio=decrease,pad=1280:720:(ow-iw)/2:(oh-ih)/2,setsar=1,fps=15,\
         drawtext={bold}:textfile=lapse.txt:fontsize=40:fontcolor=white:box=1:boxcolor=black@0.6:boxborderw=12:x=w-tw-30:y=h-th-30,trim=duration={VIDEO_S}[out]"
    );
    encode(work, "stills.txt", &g)
}
