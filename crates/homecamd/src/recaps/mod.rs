//! Day recaps: for each camera and day (in the home's timezone), a picture of up to 9 moments
//! cropped to what moved, with an hourly activity strip, and a 10 s video of the best 5 moments,
//! whole room, sped up to 3x. A quiet day gets a time-lapse of its stills instead.
//!
//! The home computer builds them after midnight, for every finished day with footage and no recap (so
//! days missed while it was off get theirs too). A day is built again only when footage it lacks
//! arrives (late, from a camera's outbox) or the owner deletes something from it; footage the
//! disk floor removes never changes a recap. They are pieces like any other, so they reach the
//! server; a rebuild has a higher `seq` and replaces the older one in every store. Pictures are
//! kept, videos 90 days.
//! Drawing is done by ffmpeg (already needed for moments): no image or font code here.

use std::fmt::Write as _;
use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::Mutex;

use crate::common::marks;
use domain::{Kind, Ms, Piece, Recording};
use jiff::civil::Date;
use jiff::tz::TimeZone;
use jiff::Timestamp;
use storage::db::Store;

type Error = Box<dyn std::error::Error + Send + Sync>;

const VIDEO_S: f64 = 10.0;
const MAX_TILES: usize = 9;
const MAX_VIDEOS: usize = 5;
const MAX_SPEED: f64 = 3.0;
/// stills in a quiet day's time-lapse (15 fps for 10 s)
const MAX_STILLS: usize = 150;
const KEEP_VIDEO_DAYS: i64 = 90;
/// a recordings close to one already chosen counts less, within this
const SPREAD_MS: f64 = 15.0 * 60_000.0;
// picture layout
const TW: u32 = 640;
const TH: u32 = 360;
const GAP: u32 = 8;
const HEAD: u32 = 110;
const STRIP: u32 = 56;

/// One day in the home's timezone.
pub struct Day {
    pub date: Date,
    pub start: Ms,
    pub end: Ms,
    tz: TimeZone,
}

impl Day {
    pub fn of(date: Date, tz: &TimeZone) -> Result<Self, Error> {
        let at = |d: Date| -> Result<Ms, Error> { Ok(d.to_zoned(tz.clone())?.timestamp().as_millisecond()) };
        Ok(Self { date, start: at(date)?, end: at(date.tomorrow()?)?, tz: tz.clone() })
    }

    fn clock(&self, ms: Ms) -> jiff::Zoned {
        Timestamp::from_millisecond(ms).unwrap_or(Timestamp::UNIX_EPOCH).to_zoned(self.tz.clone())
    }

    fn hhmm(&self, ms: Ms, hour12: bool) -> String {
        let t = self.clock(ms);
        domain::time_words(t.hour().unsigned_abs().into(), t.minute().unsigned_abs().into(), hour12)
    }
}

/// A finished recap: the picture, the video (none if no moment could be read), and a line for logs.
pub struct Built {
    pub picture: Vec<u8>,
    pub video: Option<Vec<u8>>,
    pub summary: String,
}

/// The `n` best recordings, spread over the day, in time order.
fn pick(moving: &[Recording], n: usize) -> Vec<Recording> {
    let mut left: Vec<&Recording> = moving.iter().collect();
    let mut chosen: Vec<&Recording> = vec![];
    while !left.is_empty() && chosen.len() < n {
        let value = |p: &Recording| {
            let near = chosen.iter().map(|c| (p.start - c.start).abs() as f64).fold(SPREAD_MS, f64::min);
            p.worth() * (0.25 + 0.75 * (near / SPREAD_MS).min(1.0))
        };
        let best = (0..left.len()).max_by(|&a, &b| value(left[a]).total_cmp(&value(left[b]))).expect("left is not empty");
        chosen.push(left.remove(best));
    }
    let mut out: Vec<Recording> = chosen.into_iter().cloned().collect();
    out.sort_by_key(|p| p.start);
    out
}

/// The part of a picture showing what moved, at 16:9, as fractions of its width and height:
/// (w, h, x, y). Room around the movement, and at least 45% of the width.
fn crop(boxes: &[[f32; 4]], aspect: f64) -> (f64, f64, f64, f64) {
    // in units of the picture's height: it is `aspect` wide and 1 high
    let (w_full, ratio) = (aspect, 16.0 / 9.0);
    let (cx, cy, mut cw) = if boxes.is_empty() {
        (w_full / 2.0, 0.5, w_full)
    } else {
        let x0 = f64::from(boxes.iter().map(|b| b[0]).fold(1.0, f32::min));
        let y0 = f64::from(boxes.iter().map(|b| b[1]).fold(1.0, f32::min));
        let x1 = f64::from(boxes.iter().map(|b| b[2]).fold(0.0, f32::max));
        let y1 = f64::from(boxes.iter().map(|b| b[3]).fold(0.0, f32::max));
        (f64::midpoint(x0, x1) * w_full, f64::midpoint(y0, y1), ((x1 - x0) * w_full * 1.6).max((y1 - y0) * 1.6 * ratio).max(w_full * 0.45))
    };
    cw = cw.min(w_full);
    let mut ch = cw / ratio;
    if ch > 1.0 {
        ch = 1.0;
        cw = ratio;
    }
    let left = (cx - cw / 2.0).clamp(0.0, w_full - cw);
    let top = (cy - ch / 2.0).clamp(0.0, 1.0 - ch);
    (cw / w_full, ch, left / w_full, top)
}

/// Bold and regular fonts as drawtext options: copied into `work` (simple names avoid
/// filtergraph escaping), or left to ffmpeg's fontconfig if none is found.
struct Fonts {
    bold: String,
    regular: String,
}

/// Windows has no fontconfig to ask: its own font, else the one all have.
#[cfg(windows)]
fn fonts(work: &Path) -> Fonts {
    let dir = Path::new(&std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into())).join("Fonts");
    let take = |files: [&str; 2], name: &str| match files.iter().find_map(|f| fs::copy(dir.join(f), work.join(name)).ok()) {
        Some(_) => format!("fontfile={name}"),
        None => "font=sans".into(),
    };
    Fonts { bold: take(["segoeuib.ttf", "arialbd.ttf"], "bold.ttf"), regular: take(["segoeui.ttf", "arial.ttf"], "regular.ttf") }
}

#[cfg(not(windows))]
fn fonts(work: &Path) -> Fonts {
    let find = |pattern: &str, name: &str| -> String {
        #[allow(clippy::literal_string_with_formatting_args, reason = "fc-match's own format")]
        let file = Command::new("fc-match").args(["-f", "%{file}", pattern]).stderr(Stdio::null()).output().ok().map(|o| String::from_utf8_lossy(&o.stdout).into_owned());
        match file.filter(|f| !f.is_empty()).and_then(|f| fs::copy(&f, work.join(name)).ok()) {
            Some(_) => format!("fontfile={name}"),
            None => "font=sans".into(),
        }
    };
    Fonts { bold: find("sans:bold", "bold.ttf"), regular: find("sans", "regular.ttf") }
}

fn ffmpeg(work: &Path, args: &[String]) -> Result<(), Error> {
    let out = Command::new(std::env::var("FFMPEG").unwrap_or_else(|_| "ffmpeg".into()))
        .current_dir(work)
        .args(["-v", "error", "-nostdin", "-y", "-filter_complex_threads", "1"])
        .args(args)
        .stdin(Stdio::null())
        .output()?;
    if !out.status.success() {
        return Err(format!("ffmpeg: {}", String::from_utf8_lossy(&out.stderr).lines().last().unwrap_or("failed")).into());
    }
    Ok(())
}

/// A tile: one picture cropped, scaled and labeled.
struct Tile {
    file: String,
    crop: (f64, f64, f64, f64),
    label: String,
}

/// The day's picture: title, activity by hour, tiles.
fn picture(work: &Path, f: &Fonts, title: &str, subtitle: &str, per_hour: &[f64; 24], tiles: &[Tile]) -> Result<Vec<u8>, Error> {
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
        let _ = write!(g, ",drawbox=x={}:y={HEAD}:w={}:h=26:color=0x{:02x}{:02x}{:02x}:t=fill", (x + 1.0) as u32, (cell - 3.0) as u32, mix(40.0, 255.0), mix(40.0, 180.0), mix(44.0, 60.0));
        if hr % 3 == 0 {
            let _ = write!(g, ",drawtext={regular}:text={hr:02}:fontsize=18:fontcolor=0x8c8c91:x={}:y={}", (x + 2.0) as u32, HEAD + 30);
        }
    }
    g.push_str("[bg0]");
    let mut args = vec![];
    for (i, t) in tiles.iter().enumerate() {
        args.extend(["-i".to_string(), t.file.clone()]);
        fs::write(work.join(format!("tile{i}.txt")), &t.label)?;
        let (cw, ch, cx, cy) = t.crop;
        let _ = write!(
            g,
            ";[{i}:v]crop=w=iw*{cw:.4}:h=ih*{ch:.4}:x=iw*{cx:.4}:y=ih*{cy:.4},scale={TW}:{TH}:force_original_aspect_ratio=increase,crop={TW}:{TH},setsar=1,\
             drawtext={bold}:textfile=tile{i}.txt:fontsize=30:fontcolor=white:box=1:boxcolor=black:boxborderw=8:x=16:y=h-th-18[t{i}]"
        );
    }
    for i in 0..tiles.len() {
        let (r, c) = (i as u32 / cols, i as u32 % cols);
        let _ = write!(g, ";[bg{i}][t{i}]overlay=x={}:y={}[bg{}]", GAP + c * (TW + GAP), HEAD + STRIP + GAP + r * (TH + GAP), i + 1);
    }
    args.extend(["-filter_complex".into(), g, "-map".into(), format!("[bg{}]", tiles.len()), "-frames:v".into(), "1".into(), "-q:v".into(), "3".into(), "recap.jpg".into()]);
    ffmpeg(work, &args)?;
    Ok(fs::read(work.join("recap.jpg"))?)
}

/// A moment for the video: its file, frames, length, and where its peak is (s from its start).
struct Moment {
    file: String,
    frames: u64,
    secs: f64,
    peak_s: f64,
    label: String,
}

/// The video: the busiest seconds of each moment, sped up as needed, about 10 s in all. Each moment is
/// cut on its own (one decoder at a time keeps memory low), then they are joined and encoded once.
fn video(work: &Path, f: &Fonts, moments: &[Moment]) -> Result<Vec<u8>, Error> {
    let bold = &f.bold;
    let per = VIDEO_S / moments.len() as f64;
    let mut list = String::new();
    for (i, c) in moments.iter().enumerate() {
        let window = c.secs.min(per * MAX_SPEED);
        let speed = (window / per).max(1.0);
        let start = (c.peak_s - window / 2.0).clamp(0.0, (c.secs - window).max(0.0));
        let label = if speed > 1.05 { format!("{}  ×{}", c.label, format!("{speed:.1}").trim_end_matches(".0")) } else { c.label.clone() };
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
        ffmpeg(work, &["-threads", "2", "-i", &c.file, "-filter_complex", &g, "-map", "[out]", "-c:v", "mjpeg", "-q:v", "2", "-threads", "2", &part].map(String::from))?;
        let _ = writeln!(list, "file '{part}'");
    }
    fs::write(work.join("parts.txt"), list)?;
    encode(work, "parts.txt", "[0:v]null[out]")
}

/// Encodes a concat list through a filtergraph ending in `[out]`, with the day's picture (already
/// in `work`) as the file's cover, so players and file lists show it as the picture.
fn encode(work: &Path, list: &str, graph: &str) -> Result<Vec<u8>, Error> {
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

/// A quiet day's video: its stills, evenly picked, as a 10 s time-lapse.
fn timelapse(work: &Path, f: &Fonts, files: &[String], label: &str) -> Result<Vec<u8>, Error> {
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

/// `n` items spread evenly over `v` (all if fewer).
fn spread<T: Clone>(v: &[T], n: usize) -> Vec<T> {
    if v.len() <= n {
        return v.to_vec();
    }
    (0..n).map(|i| v[i * (v.len() - 1) / (n - 1).max(1)].clone()).collect()
}

/// What a day's recap was built from: its movement recordings (`id:rev`) and how many stills.
/// Kept per day in the store (kv `recap:{camera}:{date}`).
#[derive(serde::Serialize, serde::Deserialize, PartialEq, Debug, Default)]
struct Basis {
    recordings: Vec<String>,
    stills: usize,
}

impl Basis {
    fn of(store: &Store, home_id: &str, camera: &str, day: &Day) -> Result<Self, Error> {
        let recordings = moving(store, home_id, camera, day)?.iter().map(|p| format!("{}:{}", p.id, p.rev)).collect();
        Ok(Self { recordings, stills: store.pieces(home_id, camera, Kind::Still, day.start, day.end)?.len() })
    }

    /// Footage arrived that the recap lacks: a new or changed recording, or (for a quiet day's
    /// time-lapse) 10 more stills. Footage that went away does not count: the disk floor takes
    /// old video, and the recap is all that is left of it.
    fn grew(&self, now: &Self) -> bool {
        now.recordings.iter().any(|p| !self.recordings.contains(p)) || now.stills >= self.stills + 10
    }
}

/// The day's movement recordings whose picture this store has (old days lose pieces to the disk
/// floor, video first).
fn moving(store: &Store, home_id: &str, camera: &str, day: &Day) -> Result<Vec<Recording>, Error> {
    let mut v = store.recordings(home_id, camera, day.start, day.end)?;
    v.retain(|p| p.start >= day.start && !p.open && p.is_movement() && p.picture.as_deref().is_some_and(|h| store.has(h).unwrap_or(false)));
    Ok(v)
}

/// A moment bytes (init and chunks), unless a piece of it is gone.
fn video_bytes(store: &Store, pieces: &[Piece]) -> Result<Option<Vec<u8>>, Error> {
    let mut mp4 = vec![];
    for x in pieces {
        match store.read(&x.hash)? {
            Some(b) => mp4.extend(b),
            None => return Ok(None),
        }
    }
    Ok(Some(mp4))
}

fn bytes(store: &Store, hash: &str) -> Result<Vec<u8>, Error> {
    store.read(hash)?.ok_or_else(|| format!("piece {hash} is missing").into())
}

/// Build one camera's recap of `day` in `work` (an empty folder). `None`: nothing to show.
pub fn build(store: &Mutex<Store>, home_id: &str, camera: &str, label: &str, day: &Day, work: &Path) -> Result<Option<Built>, Error> {
    let date = day.clock(day.start).strftime("%a %d %b %Y").to_string();
    let hour12 = marks::hour12(&store.lock().expect("store lock"));
    // read what is needed with the store locked, then draw without it
    let (moving, tiles, moments, stills) = {
        let st = store.lock().expect("store lock");
        let moving = moving(&st, home_id, camera, day)?;
        let chosen = pick(&moving, MAX_TILES);
        let mut tiles = vec![];
        for (i, p) in chosen.iter().enumerate() {
            let file = format!("pic{i}.jpg");
            fs::write(work.join(&file), bytes(&st, p.picture.as_deref().unwrap_or_default())?)?;
            let aspect = if p.width > 0 && p.height > 0 { f64::from(p.width) / f64::from(p.height) } else { 16.0 / 9.0 };
            let secs = ((p.end - p.start) / 1000).max(1);
            tiles.push(Tile { file, crop: crop(&p.boxes, aspect), label: format!("{}  ·  {secs} s", day.hhmm(p.start, hour12)) });
        }
        let mut best = chosen;
        best.sort_by(|a, b| b.worth().total_cmp(&a.worth()));
        best.truncate(MAX_VIDEOS);
        best.sort_by_key(|p| p.start);
        let mut moments = vec![];
        for p in &best {
            let pieces: Vec<Piece> = st.recording_video(home_id, camera, &p.id)?;
            let Some(mp4) = video_bytes(&st, &pieces)? else { continue };
            let chunks: Vec<&Piece> = pieces.iter().filter(|x| x.kind == Kind::Chunk).collect();
            let (Some(first), Some(last), Ok(split)) = (chunks.first(), chunks.last(), media::split(&mp4)) else { continue };
            let frames: u64 = split.fragments.iter().map(|f| u64::from(f.samples)).sum();
            let secs = (last.t1 - first.t0) as f64 / 1000.0;
            if frames == 0 || secs <= 0.0 {
                continue;
            }
            let peak_at = p.picture.as_deref().and_then(|h| st.piece(h).ok().flatten()).map_or(p.start, |x| x.t0);
            let file = format!("moment{}.mp4", moments.len());
            fs::write(work.join(&file), &mp4)?;
            moments.push(Moment { file, frames, secs, peak_s: (peak_at - first.t0) as f64 / 1000.0, label: day.hhmm(p.start, hour12) });
        }
        let stills = if moving.is_empty() { st.pieces(home_id, camera, Kind::Still, day.start, day.end)? } else { vec![] };
        let mut still_files = vec![];
        for (i, s) in spread(&stills, MAX_STILLS).iter().enumerate() {
            let file = format!("still{i:04}.jpg");
            fs::write(work.join(&file), bytes(&st, &s.hash)?)?;
            still_files.push((file, s.t0));
        }
        (moving, tiles, moments, still_files)
    };

    let fonts = fonts(work);
    let mut per_hour = [0.0; 24];
    for p in &moving {
        per_hour[day.clock(p.start).hour().clamp(0, 23) as usize] += (p.end - p.start) as f64 / 60_000.0;
    }
    if !moving.is_empty() {
        let mins: f64 = per_hour.iter().sum();
        let n = moving.len();
        let subtitle = format!("{n} {} with movement, {} in all", if n == 1 { "recording" } else { "recordings" }, minutes(mins));
        let picture = picture(work, &fonts, &format!("{label}  ·  {date}"), &subtitle, &per_hour, &tiles)?;
        let video = if moments.is_empty() { None } else { Some(video(work, &fonts, &moments)?) };
        let summary = format!("{n} recordings, {} tiles, {} moments", tiles.len(), moments.len());
        return Ok(Some(Built { picture, video, summary }));
    }
    if stills.is_empty() {
        return Ok(None);
    }
    // a quiet day: some of its stills, and all of them as a time-lapse
    let tiles: Vec<Tile> = spread(&stills, MAX_TILES).into_iter().map(|(file, t)| Tile { file, crop: crop(&[], 16.0 / 9.0), label: day.hhmm(t, hour12) }).collect();
    let picture = picture(work, &fonts, &format!("{label}  ·  {date}"), "No movement this day", &per_hour, &tiles)?;
    let files: Vec<String> = stills.iter().map(|(f, _)| f.clone()).collect();
    let (from, to) = (stills.first().map_or(day.start, |s| s.1), stills.last().map_or(day.end, |s| s.1));
    let video = timelapse(work, &fonts, &files, &format!("{}–{} time-lapse", day.hhmm(from, hour12), day.hhmm(to, hour12)))?;
    Ok(Some(Built { picture, video: Some(video), summary: format!("quiet, {} stills", files.len()) }))
}

fn minutes(m: f64) -> String {
    if m < 1.0 {
        format!("{} s", (m * 60.0).round())
    } else if m < 90.0 {
        format!("{} min", m.round())
    } else {
        format!("{:.1} h", m / 60.0)
    }
}

/// Run `f` in an empty folder `dir`, removed afterwards.
fn in_work<T>(dir: &Path, f: impl FnOnce(&Path) -> Result<T, Error>) -> Result<T, Error> {
    let _ = fs::remove_dir_all(dir);
    fs::create_dir_all(dir)?;
    let r = f(dir);
    let _ = fs::remove_dir_all(dir);
    r
}

/// One pass over the home's cameras: build the recaps of the last finished days that are new or
/// changed, and drop recap videos past their 90 days. Blocking (runs ffmpeg).
pub fn run_once(store: &Mutex<Store>, home_id: &str, tz: &TimeZone, now: Timestamp) -> Result<(), Error> {
    let today = now.to_zoned(tz.clone()).date();
    let cameras: Vec<_> = {
        let st = store.lock().expect("store lock");
        st.cameras(home_id)?.into_iter().filter(|c| marks::approved(&st, &c.id)).collect()
    };
    let work_root = store.lock().expect("store lock").root().join("recap-work");
    for camera in &cameras {
        let keep_from = now.as_millisecond() - KEEP_VIDEO_DAYS * 86_400_000;
        store.lock().expect("store lock").delete_recaps(home_id, &camera.id, Kind::RecapVideo, 0, keep_from)?;
        // every finished day since the camera's first footage, newest first
        let first = {
            let st = store.lock().expect("store lock");
            [Kind::Recording, Kind::Still].iter().filter_map(|k| st.span(home_id, Some(&camera.id), *k).ok()?.0).min()
        };
        let Some(first) = first else { continue };
        let first = Timestamp::from_millisecond(first)?.to_zoned(tz.clone()).date();
        let mut date = today;
        while date > first {
            date = date.yesterday()?;
            let day = Day::of(date, tz)?;
            let key = marks::recap_key(&camera.id, day.date);
            let basis = {
                let st = store.lock().expect("store lock");
                let now = Basis::of(&st, home_id, &camera.id, &day)?;
                let built: Option<Basis> = st.get(&key)?.and_then(|v| serde_json::from_str(&v).ok());
                if built.is_some_and(|b| !b.grew(&now)) {
                    continue;
                }
                now
            };
            let built = in_work(&work_root, |w| build(store, home_id, &camera.id, &camera.name, &day, w));
            let mut st = store.lock().expect("store lock");
            match built {
                Ok(Some(b)) => {
                    keep(&mut st, home_id, &camera.id, &day, &b.picture, b.video.as_deref(), now)?;
                    eprintln!("homecamd: recap of {} for {}: {}, picture {} KB, video {} KB", camera.name, day.date, b.summary, b.picture.len() / 1024, b.video.as_ref().map_or(0, |v| v.len() / 1024));
                }
                Ok(None) => {
                    for kind in [Kind::Recap, Kind::RecapVideo] {
                        st.delete_recaps(home_id, &camera.id, kind, day.start, day.start + 1)?;
                    }
                }
                Err(e) => {
                    // tried again on the next pass, which is when it might work (a piece arrives)
                    eprintln!("homecamd: recap of {} for {} failed: {e}", camera.name, day.date);
                    continue;
                }
            }
            st.set(&key, &serde_json::to_string(&basis)?)?;
        }
    }
    Ok(())
}

/// Store a day's recap, replacing an older build. Its video only while within the days videos
/// are kept.
fn keep(st: &mut Store, home_id: &str, camera: &str, day: &Day, picture: &[u8], video: Option<&[u8]>, now: Timestamp) -> Result<(), Error> {
    // a build number that only grows (the clock, or past the last build)
    let last = st.pieces(home_id, camera, Kind::Recap, day.start, day.start + 1)?.iter().map(|p| p.seq).max().unwrap_or(0);
    let seq = (now.as_second() as u32).max(last + 1);
    let put = |st: &mut Store, kind: Kind, bytes: &[u8]| st.put(&Piece::new(home_id, camera, kind, day.start, day.end, None, seq, bytes), bytes);
    put(st, Kind::Recap, picture)?;
    match video.filter(|_| day.end > now.as_millisecond() - KEEP_VIDEO_DAYS * 86_400_000) {
        Some(v) => {
            put(st, Kind::RecapVideo, v)?;
        }
        None => {
            st.delete_recaps(home_id, camera, Kind::RecapVideo, day.start, day.start + 1)?;
        }
    }
    Ok(())
}

/// Add a recap made elsewhere (`recap.jpg`, and `recap.mp4` if there is one, in `dir`) for a day
/// from before the store had footage. The day counts as built from what the store has of it now, so the home computer's
/// pass leaves it alone until more footage arrives.
pub fn add(store: &Mutex<Store>, home_id: &str, camera: &str, date: &str, tz: &str, dir: &Path) -> Result<(), Error> {
    let day = Day::of(date.parse()?, &marks::zone(tz))?;
    let picture = fs::read(dir.join("recap.jpg"))?;
    let video = fs::read(dir.join("recap.mp4")).ok();
    let mut st = store.lock().expect("store lock");
    if st.camera(home_id, camera)?.is_none() {
        return Err(format!("no camera {camera} in home {home_id}").into());
    }
    keep(&mut st, home_id, camera, &day, &picture, video.as_deref(), Timestamp::now())?;
    let basis = Basis::of(&st, home_id, camera, &day)?;
    st.set(&marks::recap_key(camera, day.date), &serde_json::to_string(&basis)?)?;
    eprintln!("homecamd: recap of {camera} for {date} added: picture {} KB, video {} KB", picture.len() / 1024, video.map_or(0, |v| v.len() / 1024));
    Ok(())
}

/// Build one day's recap into files, without touching the store's recaps (for trying it out).
pub fn to_files(store: &Mutex<Store>, home_id: &str, camera: &str, date: &str, tz: &str, out: &Path) -> Result<(), Error> {
    let day = Day::of(date.parse()?, &marks::zone(tz))?;
    let label = store.lock().expect("store lock").camera(home_id, camera)?.map_or_else(|| camera.to_string(), |c| c.name);
    let b = in_work(&out.join("work"), |w| build(store, home_id, camera, &label, &day, w))?.ok_or("nothing recorded that day")?;
    fs::write(out.join("recap.jpg"), &b.picture)?;
    if let Some(v) = &b.video {
        fs::write(out.join("recap.mp4"), v)?;
    }
    eprintln!("homecamd: recap {}: picture {} KB, video {} KB", b.summary, b.picture.len() / 1024, b.video.map_or(0, |v| v.len() / 1024));
    Ok(())
}

const RECAPS_USAGE: &str = "usage:
  homecamd-recaps
      every 10 minutes, build the recaps of finished days that lack one, at low priority.
      Environment: STORE_DIR, HOME_ID and INDEX_FILE (as the computer's)
  homecamd-recaps once
      one pass now using STORE_DIR and HOME_ID from the environment (ideal for a systemd timer)
  homecamd-recaps build <store dir> <home_id> <camera> <YYYY-MM-DD> <time zone> <out dir>
      build one day's recap (recap.jpg, recap.mp4) into a folder, for trying it out
  homecamd-recaps once <store dir> <home_id> <time zone> [YYYY-MM-DD]
      one pass now (as if that day were today)
  homecamd-recaps add <store dir> <home_id> <camera> <YYYY-MM-DD> <time zone> <dir>
      add a recap made elsewhere (dir/recap.jpg, dir/recap.mp4) for a day from before the
      store (e.g. built from old recordings)";

/// Command-line entrypoint for the `recaps` role (invoked by `homecamd-recaps` and `homecamd recaps`).
pub fn cli_main(args: &[String]) {
    use crate::common::cli::{die, end_with_parent, need_env, open_store};
    let open = |path: &str| Mutex::new(open_store(Path::new(path)));
    let arg = |i: usize| args.get(i).cloned().unwrap_or_else(|| die(RECAPS_USAGE));
    match args.first().map(String::as_str) {
        Some("build") => {
            let [store, home_id, camera, date, tz, out] = [1, 2, 3, 4, 5, 6].map(arg);
            fs::create_dir_all(&out).unwrap_or_else(|e| die(&e.to_string()));
            to_files(&open(&store), &home_id, &camera, &date, &tz, &std::path::PathBuf::from(out)).unwrap_or_else(|e| die(&e.to_string()));
        }
        Some("add") => {
            let [store, home_id, camera, date, tz, dir] = [1, 2, 3, 4, 5, 6].map(arg);
            add(&open(&store), &home_id, &camera, &date, &tz, &std::path::PathBuf::from(dir)).unwrap_or_else(|e| die(&e.to_string()));
        }
        Some("once") if args.len() == 1 => {
            platform::lowest_priority();
            let (store, home_id) = (open(&need_env("STORE_DIR", RECAPS_USAGE)), need_env("HOME_ID", RECAPS_USAGE));
            if store.lock().expect("store lock").get("in_charge").ok().flatten().as_deref() == Some("0") {
                return;
            }
            let tz = store.lock().expect("store lock").get("home_tz").ok().flatten().unwrap_or_default();
            if let Err(e) = run_once(&store, &home_id, &marks::zone(&tz), Timestamp::now()) {
                die(&e.to_string());
            }
        }
        Some("once") => {
            let [store, home_id, tz] = [1, 2, 3].map(arg);
            let zone = marks::zone(&tz);
            let now = match args.get(4) {
                Some(d) => d.parse::<Date>().and_then(|d| d.to_zoned(zone.clone())).map_or_else(|e| die(&e.to_string()), |z| z.timestamp() + jiff::SignedDuration::from_hours(12)),
                None => Timestamp::now(),
            };
            run_once(&open(&store), &home_id, &zone, now).unwrap_or_else(|e| die(&e.to_string()));
        }
        None => {
            platform::lowest_priority();
            end_with_parent(|| std::process::exit(0));
            let (store, home_id) = (open(&need_env("STORE_DIR", RECAPS_USAGE)), need_env("HOME_ID", RECAPS_USAGE));
            eprintln!("homecamd-recaps: day recaps for home {home_id}");
            loop {
                if store.lock().expect("store lock").get("in_charge").ok().flatten().as_deref() == Some("0") {
                    std::thread::sleep(std::time::Duration::from_secs(60));
                    continue;
                }
                let tz = store.lock().expect("store lock").get("home_tz").ok().flatten().unwrap_or_default();
                if let Err(e) = run_once(&store, &home_id, &marks::zone(&tz), Timestamp::now()) {
                    eprintln!("homecamd-recaps: {e}");
                }
                std::thread::sleep(std::time::Duration::from_secs(600));
            }
        }
        _ => die(RECAPS_USAGE),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_new_footage_rebuilds() {
        let b = |p: &[&str], stills: usize| Basis { recordings: p.iter().map(ToString::to_string).collect(), stills };
        let built = b(&["a:1", "b:1"], 100);
        assert!(!built.grew(&b(&["a:1", "b:1"], 100)), "nothing changed");
        assert!(!built.grew(&b(&["a:1"], 20)), "the disk floor took a recording and stills");
        assert!(!built.grew(&b(&[], 0)), "all footage gone: the recap stays");
        assert!(built.grew(&b(&["a:1", "b:1", "c:1"], 100)), "a late recording");
        assert!(built.grew(&b(&["a:1", "b:2"], 100)), "a recording closed later");
        assert!(built.grew(&b(&["a:1", "b:1"], 110)), "late stills");
    }

    #[test]
    fn crops_stay_inside_and_keep_16_9() {
        for (boxes, aspect) in [(vec![], 16.0 / 9.0), (vec![[0.9, 0.8, 1.0, 1.0]], 16.0 / 9.0), (vec![[0.0, 0.0, 0.05, 0.05]], 4.0 / 3.0), (vec![[0.1, 0.1, 0.9, 0.9]], 16.0 / 9.0)] {
            let (w, h, x, y) = crop(&boxes, aspect);
            assert!(x >= 0.0 && y >= 0.0 && x + w <= 1.0 + 1e-9 && y + h <= 1.0 + 1e-9, "{boxes:?}");
            assert!((w * aspect / h - 16.0 / 9.0).abs() < 1e-6, "{boxes:?}");
        }
        // small movement: at least 45% of the width around it
        assert!((crop(&[[0.5, 0.5, 0.52, 0.52]], 16.0 / 9.0).0 - 0.45).abs() < 1e-9);
    }

    #[test]
    fn picks_spread_over_the_day() {
        let p = |start: Ms, pct: f32| Recording {
            id: format!("p{start}"),
            home_id: "h".into(),
            camera: "c".into(),
            start,
            end: start + 10_000,
            open: false,
            rev: 1,
            kind: "motion".into(),
            peak_pct: pct,
            moving_frames: 10,
            boxes: vec![],
            picture: None,
            codec: None,
            width: 0,
            height: 0,
            video_end: None,
            recognition: None,
        };
        // three strong recordings within a minute, one weaker hours away: the far one makes the cut
        let v = vec![p(0, 10.0), p(20_000, 9.9), p(40_000, 9.8), p(4 * 3_600_000, 5.0)];
        let got: Vec<Ms> = pick(&v, 2).iter().map(|p| p.start).collect();
        assert_eq!(got, vec![0, 4 * 3_600_000]);
        assert_eq!(spread(&[1, 2, 3, 4, 5, 6, 7], 3), vec![1, 4, 7]);
    }

    #[test]
    fn days_follow_the_timezone() {
        let tz = TimeZone::get("America/Sao_Paulo").unwrap();
        let d = Day::of(Date::constant(2026, 12, 10), &tz).unwrap();
        assert_eq!(d.end - d.start, 86_400_000);
        assert_eq!((d.hhmm(d.start, false), d.hhmm(d.start, true)), ("00:00".into(), "12:00\u{a0}AM".into()));
    }
}
