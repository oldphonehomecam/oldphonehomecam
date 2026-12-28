//! The day's picture: title, activity by hour, tiles.

use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use shared::Error;

use crate::adapters::ffmpeg::recaps::draw::ffmpeg;
use crate::adapters::ffmpeg::recaps::fonts::Fonts;
use crate::models::recaps::scenes::Tile;

// picture layout
pub(crate) const TW: u32 = 640;

pub(crate) const TH: u32 = 360;

pub(crate) const GAP: u32 = 8;

pub(crate) const HEAD: u32 = 110;

pub(crate) const STRIP: u32 = 56;

/// The day's picture: title, activity by hour, tiles.
pub(crate) fn picture(
    work: &Path,
    f: &Fonts,
    title: &str,
    subtitle: &str,
    per_hour: &[f64; 24],
    tiles: &[Tile],
) -> Result<Vec<u8>, Error> {
    let Fonts { bold, regular } = f;
    let n = tiles.len() as u32;
    let cols = match n {
        0 | 1 => 1,
        2..=4 => 2,
        _ => 3,
    };
    let rows = n.div_ceil(cols).max(1);
    let (w, h) = (cols * TW + (cols + 1) * GAP, HEAD + STRIP + rows * (TH + GAP) + GAP);
    fs::write(work.join("title.txt"), title)?;
    fs::write(work.join("sub.txt"), subtitle)?;
    let mut g = format!(
        "color=c=0x121214:s={w}x{h}:d=1,drawtext={bold}:textfile=title.txt:fontsize=40:fontcolor=white:x={}:y=18,\
         drawtext={regular}:textfile=sub.txt:fontsize=26:fontcolor=0xaaaaaf:x={}:y=66",
        GAP + 8,
        GAP + 8
    );
    // one cell per hour, brighter for more movement
    let peak = per_hour.iter().copied().fold(0.0, f64::max).max(1e-9);
    let cell = f64::from(w - 2 * GAP) / 24.0;
    for (hr, m) in per_hour.iter().enumerate() {
        let a = if *m <= 0.0 { 0.0 } else { 0.25 + 0.75 * m / peak };
        let mix = |c0: f64, c1: f64| (c1 * a + c0 * (1.0 - a)) as u8;
        let x = f64::from(GAP) + hr as f64 * cell;
        let _ = write!(
            g,
            ",drawbox=x={}:y={HEAD}:w={}:h=26:color=0x{:02x}{:02x}{:02x}:t=fill",
            (x + 1.0) as u32,
            (cell - 3.0) as u32,
            mix(40.0, 255.0),
            mix(40.0, 180.0),
            mix(44.0, 60.0)
        );
        if hr % 3 == 0 {
            let _ = write!(
                g,
                ",drawtext={regular}:text={hr:02}:fontsize=18:fontcolor=0x8c8c91:x={}:y={}",
                (x + 2.0) as u32,
                HEAD + 30
            );
        }
    }
    g.push_str("[bg0]");
    let mut args = vec![];
    for (i, t) in tiles.iter().enumerate() {
        args.extend(["-i".to_string(), t.file.clone()]);
        fs::write(work.join(format!("tile{i}.txt")), &t.label)?;
        let [cx, cy, cw, ch] = t.crop;
        let _ = write!(
            g,
            ";[{i}:v]crop=w=iw*{cw:.4}:h=ih*{ch:.4}:x=iw*{cx:.4}:y=ih*{cy:.4},scale={TW}:{TH}:force_original_aspect_ratio=increase,crop={TW}:{TH},setsar=1,\
             drawtext={bold}:textfile=tile{i}.txt:fontsize=30:fontcolor=white:box=1:boxcolor=black:boxborderw=8:x=16:y=h-th-18[t{i}]"
        );
    }
    for i in 0..tiles.len() {
        let (r, c) = (i as u32 / cols, i as u32 % cols);
        let _ = write!(
            g,
            ";[bg{i}][t{i}]overlay=x={}:y={}[bg{}]",
            GAP + c * (TW + GAP),
            HEAD + STRIP + GAP + r * (TH + GAP),
            i + 1
        );
    }
    args.extend([
        "-filter_complex".into(),
        g,
        "-map".into(),
        format!("[bg{}]", tiles.len()),
        "-frames:v".into(),
        "1".into(),
        "-q:v".into(),
        "3".into(),
        "recap.jpg".into(),
    ]);
    ffmpeg(work, &args)?;
    Ok(fs::read(work.join("recap.jpg"))?)
}
