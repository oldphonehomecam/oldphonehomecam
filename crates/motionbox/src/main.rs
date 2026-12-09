//! motionbox: find the periods with movement in recorded video, and save one picture per period.
//!
//! ffmpeg decodes each file to tiny grayscale frames (2 fps, 320x184); the `detect` crate finds
//! what changed and groups it into periods; ffmpeg cuts the full-resolution picture of each
//! period's peak and draws boxes on it.

use std::collections::VecDeque;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use detect::{box_fraction, Closed, Detector, Grouper, Params, H, W};
use motionbox::clock::{fmt_day, fmt_time, name_time};

const EXTS: &[&str] = &["mp4", "mkv", "mov", "avi", "ts", "m4v", "mts", "webm", "mjpeg", "mjpg"];

const USAGE: &str = "usage: motionbox [options] <input dir or file> <output dir>

Writes <output>/YYYY-MM-DD/HH-MM-SS_to_HH-MM-SS_<n>s.jpg (one picture per period, boxes
around what moved) and <output>/YYYY-MM-DD/index.csv. Files are taken in name order; the
time of each comes from the digits in its name (2026-12-03_14-08-21, 20261203140821...),
else from its modification time minus its duration.

options:
  --watch            keep running and process new files as they appear
  --settle S         in --watch, skip files modified in the last S seconds (default 60)
  --poll S           in --watch, look for new files every S seconds (default 30)
  --ignore TEXT      skip files whose path contains TEXT (repeatable), e.g. .live.
  --from NAME        only files whose path sorts at or after NAME (e.g. 2026-12-03)
  --to NAME          only files whose path sorts before NAME; with --from/--to no state is kept
  --mask x,y,w,h     never look at this rectangle, as fractions of the frame (repeatable)
  --fps N            analysis frames per second (default 2)
  --gap S            quiet seconds that end a period (default 15)
  --min-moving N     frames with movement a period needs (default 3)
  --min-blocks N     smallest moving area, in 8x8 blocks of the 320x184 frame (default 2)
  --absorb S         a still difference joins the background after S seconds (default 10)
  --utc-offset +HH:MM  local time zone, used only for times taken from modification time
  --ffmpeg PATH      ffmpeg binary (default: ffmpeg next to this binary, else on PATH)";

struct Cfg {
    input: PathBuf,
    out: PathBuf,
    watch: bool,
    settle: u64,
    poll: u64,
    ignore: Vec<String>,
    from: String,
    to: String,
    params: Params,
    utc_offset: i64,
    ffmpeg: String,
}

fn die(msg: &str) -> ! {
    eprintln!("motionbox: {msg}");
    std::process::exit(2)
}

fn parse_args() -> Cfg {
    let mut a: VecDeque<String> = std::env::args().skip(1).collect();
    let mut pos = Vec::new();
    let mut c = Cfg {
        input: PathBuf::new(),
        out: PathBuf::new(),
        watch: false,
        settle: 60,
        poll: 30,
        ignore: vec![],
        from: String::new(),
        to: String::new(),
        params: Params::default(),
        utc_offset: 0,
        ffmpeg: String::new(),
    };
    fn val<T: std::str::FromStr>(a: &mut VecDeque<String>, k: &str) -> T {
        a.pop_front().and_then(|v| v.parse().ok()).unwrap_or_else(|| die(&format!("bad value for {k}")))
    }
    while let Some(k) = a.pop_front() {
        match k.as_str() {
            "-h" | "--help" => {
                println!("{USAGE}");
                std::process::exit(0)
            }
            "--watch" => c.watch = true,
            "--settle" => c.settle = val(&mut a, &k),
            "--poll" => c.poll = val(&mut a, &k),
            "--ignore" => c.ignore.push(val(&mut a, &k)),
            "--from" => c.from = val(&mut a, &k),
            "--to" => c.to = val(&mut a, &k),
            "--fps" => c.params.fps = val(&mut a, &k),
            "--gap" => c.params.gap_secs = val(&mut a, &k),
            "--min-moving" => c.params.min_moving = val(&mut a, &k),
            "--min-blocks" => c.params.min_blocks = val(&mut a, &k),
            "--absorb" => c.params.absorb_secs = val(&mut a, &k),
            "--ffmpeg" => c.ffmpeg = val(&mut a, &k),
            "--mask" => {
                let s: String = val(&mut a, &k);
                let v: Vec<f32> = s.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                if v.len() != 4 {
                    die("--mask wants x,y,w,h as fractions, e.g. 0,0,0.3,0.08")
                }
                c.params.masks.push([v[0], v[1], v[2], v[3]]);
            }
            "--utc-offset" => {
                let s: String = val(&mut a, &k);
                let sign = if s.starts_with('-') { -1 } else { 1 };
                let hm: Vec<i64> = s.trim_start_matches(['+', '-']).split(':').filter_map(|x| x.parse().ok()).collect();
                c.utc_offset = sign * (hm.first().copied().unwrap_or(0) * 3600 + hm.get(1).copied().unwrap_or(0) * 60);
            }
            _ if k.starts_with('-') => die(&format!("unknown option {k}\n\n{USAGE}")),
            _ => pos.push(k),
        }
    }
    if pos.len() != 2 {
        die(USAGE)
    }
    c.input = PathBuf::from(&pos[0]);
    c.out = PathBuf::from(&pos[1]);
    if c.ffmpeg.is_empty() {
        let beside = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.join("ffmpeg")));
        c.ffmpeg = match beside {
            Some(p) if p.is_file() => p.to_string_lossy().into_owned(),
            _ => "ffmpeg".into(),
        };
    }
    c
}

fn probe_duration(ffmpeg: &str, path: &Path) -> Option<f64> {
    let out = Command::new(ffmpeg).args(["-nostdin", "-hide_banner", "-i"]).arg(path).stdin(Stdio::null()).output().ok()?;
    let err = String::from_utf8_lossy(&out.stderr);
    let d = err.split("Duration: ").nth(1)?.split(',').next()?;
    let p: Vec<f64> = d.split(':').filter_map(|x| x.trim().parse().ok()).collect();
    (p.len() == 3).then(|| p[0] * 3600.0 + p[1] * 60.0 + p[2])
}

// ---------- decoding ----------

/// Decode a file to W x H gray frames at `fps`; calls `f` with (frame index, frame). Returns frames read.
fn decode(c: &Cfg, path: &Path, tail_secs: Option<u32>, mut f: impl FnMut(u64, &[u8])) -> u64 {
    let mut cmd = Command::new(&c.ffmpeg);
    // one decoder thread and no deblocking: the least CPU per frame, and blocking is harmless at 320x184
    cmd.args(["-nostdin", "-v", "error", "-threads", "1", "-skip_loop_filter", "all"]);
    if let Some(t) = tail_secs {
        cmd.args(["-sseof", &format!("-{t}")]);
    }
    cmd.arg("-i").arg(path);
    cmd.args(["-an", "-sn", "-dn", "-filter_threads", "1", "-vf", &format!("fps={},scale={W}:{H}:flags=area,format=gray", c.params.fps), "-f", "rawvideo", "-"]);
    let mut child = match cmd.stdin(Stdio::null()).stdout(Stdio::piped()).spawn() {
        Ok(ch) => ch,
        Err(e) => die(&format!("cannot run {}: {e}", c.ffmpeg)),
    };
    let mut out = child.stdout.take().unwrap();
    let mut buf = vec![0u8; W * H];
    let mut n = 0;
    while out.read_exact(&mut buf).is_ok() {
        f(n, &buf);
        n += 1;
    }
    drop(out);
    let _ = child.wait();
    n
}

// ---------- periods ----------

/// Where a peak frame came from: the file and the offset in it.
type At = (PathBuf, f64);

struct Out<'a> {
    c: &'a Cfg,
    written: u64,
}

impl Out<'_> {
    /// Save the picture and index line of a closed period (drop quietly if there is nothing to keep).
    fn close(&mut self, closed: Option<Closed<At>>) {
        let Some(closed) = closed else { return };
        let (Closed::Motion(p) | Closed::Light(p)) = &closed;
        let secs = (p.end - p.start).round().max(1.0) as i64;
        let day = self.c.out.join(fmt_day(p.start));
        let row = |kind: &str, pct: f32, img: &str, src: &str, off: f64| {
            format!("{} {},{} {},{secs},{kind},{pct:.1},{},{img},{src},{off:.1}\n",
                fmt_day(p.start), fmt_time(p.start, ':'), fmt_day(p.end), fmt_time(p.end, ':'), p.moving)
        };
        let _ = fs::create_dir_all(&day);
        let line = match (&closed, &p.peak) {
            (Closed::Motion(_), Some(peak)) => {
                let (file, off) = &peak.at;
                let name = format!("{}_to_{}_{secs}s.jpg", fmt_time(p.start, '-'), fmt_time(p.end, '-'));
                if !save_picture(self.c, file, *off, &peak.boxes, &day.join(&name)) {
                    return;
                }
                self.written += 1;
                row(p.kind(), peak.frac * 100.0, &name, &file.file_name().unwrap_or_default().to_string_lossy(), *off)
            }
            _ => row("light", p.max_frac * 100.0, "", "", 0.0), // big but never moved: lighting
        };
        let idx = day.join("index.csv");
        let new = !idx.exists();
        if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(&idx) {
            if new {
                let _ = f.write_all(b"start,end,seconds,kind,peak_pct,moving_frames,image,source,offset_s\n");
            }
            let _ = f.write_all(line.as_bytes());
        }
    }
}

fn save_picture(c: &Cfg, file: &Path, off: f64, boxes: &[[usize; 4]], dst: &Path) -> bool {
    let mut vf: Vec<String> = boxes
        .iter()
        .take(12)
        .map(|b| {
            let [fx, fy, fw, fh] = box_fraction(b);
            format!("drawbox=x=iw*{fx:.4}:y=ih*{fy:.4}:w=iw*{fw:.4}:h=ih*{fh:.4}:color=red:t=4")
        })
        .collect();
    if vf.is_empty() {
        vf.push("null".into());
    }
    let ok = Command::new(&c.ffmpeg)
        .args(["-nostdin", "-v", "error", "-threads", "1", "-ss", &format!("{off:.2}"), "-i"])
        .arg(file)
        .args(["-an", "-sn", "-dn", "-frames:v", "1", "-vf", &vf.join(","), "-q:v", "3", "-update", "1", "-y"])
        .arg(dst)
        .stdin(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    ok && dst.exists()
}

// ---------- files ----------

fn list_files(c: &Cfg, after: &str, settle: bool) -> Vec<(String, PathBuf)> {
    fn walk(dir: &Path, base: &Path, acc: &mut Vec<(String, PathBuf)>) {
        let Ok(rd) = fs::read_dir(dir) else { return };
        for e in rd.flatten() {
            let p = e.path();
            if e.file_name().to_string_lossy().starts_with('.') {
                continue;
            }
            if p.is_dir() {
                walk(&p, base, acc);
            } else if p.extension().map(|x| EXTS.contains(&x.to_string_lossy().to_lowercase().as_str())).unwrap_or(false) {
                acc.push((p.strip_prefix(base).unwrap_or(&p).to_string_lossy().into_owned(), p));
            }
        }
    }
    let mut v = vec![];
    if c.input.is_file() {
        v.push((c.input.file_name().unwrap().to_string_lossy().into_owned(), c.input.clone()));
    } else {
        walk(&c.input, &c.input, &mut v);
    }
    let now = SystemTime::now();
    v.retain(|(rel, p)| {
        rel.as_str() > after
            && rel.as_str() >= c.from.as_str()
            && (c.to.is_empty() || rel.as_str() < c.to.as_str())
            && !c.ignore.iter().any(|i| rel.contains(i.as_str()))
            && (!settle
                || fs::metadata(p).and_then(|m| m.modified()).map(|t| now.duration_since(t).unwrap_or_default().as_secs() >= c.settle).unwrap_or(false))
    });
    v.sort();
    v
}

fn file_start(c: &Cfg, rel: &str, p: &Path) -> f64 {
    if let Some(t) = name_time(rel) {
        return t;
    }
    let mtime = fs::metadata(p).and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_secs_f64()).unwrap_or(0.0);
    mtime + c.utc_offset as f64 - probe_duration(&c.ffmpeg, p).unwrap_or(0.0)
}

extern "C" {
    fn signal(sig: i32, handler: extern "C" fn(i32)) -> usize;
    fn _exit(code: i32) -> !;
}
extern "C" fn on_term(_: i32) {
    unsafe { _exit(0) } // state is saved after every file; as PID 1 in a container nothing else stops us
}

fn main() {
    unsafe {
        signal(15, on_term);
        signal(2, on_term);
    }
    let c = parse_args();
    if !c.input.exists() {
        die(&format!("{} does not exist", c.input.display()));
    }
    if fs::create_dir_all(&c.out).is_err() {
        die(&format!("cannot create {}", c.out.display()));
    }
    let state = c.out.join(".motionbox-state");
    let keep_state = c.input.is_dir() && c.from.is_empty() && c.to.is_empty();
    let mut last = if keep_state { fs::read_to_string(&state).unwrap_or_default().trim().to_string() } else { String::new() };
    let mut det = Detector::new(&c.params);
    let mut group: Grouper<At> = Grouper::new(&c.params);
    let mut out = Out { c: &c, written: 0 };
    let mut prev_end: Option<f64> = None;
    let mut idle_since = Instant::now();

    // resuming: learn the room from the end of the last file processed
    if !last.is_empty() {
        let p = c.input.join(&last);
        if p.is_file() {
            decode(&c, &p, Some(30), |_, g| {
                det.push(g);
            });
            prev_end = Some(file_start(&c, &last, &p) + probe_duration(&c.ffmpeg, &p).unwrap_or(0.0));
        }
    }

    loop {
        let files = list_files(&c, &last, c.watch);
        for (rel, path) in &files {
            let t0 = file_start(&c, rel, path);
            if prev_end.map(|e| (t0 - e).abs() > 5.0).unwrap_or(false) {
                // not continuous with the previous file: close the period, relearn the room
                out.close(group.flush());
                det = Detector::new(&c.params);
            }
            let before = out.written;
            let started = Instant::now();
            let n = decode(&c, path, None, |i, g| {
                let off = i as f64 / c.params.fps;
                let closed = group.push(t0 + off, det.push(g), || (path.clone(), off));
                out.close(closed);
            });
            if n == 0 {
                eprintln!("motionbox: {rel}: no frames decoded, skipped");
            } else {
                prev_end = Some(t0 + n as f64 / c.params.fps);
                eprintln!("motionbox: {rel}: {:.0} min, {} periods, {:.1}s", n as f64 / c.params.fps / 60.0, out.written - before, started.elapsed().as_secs_f64());
            }
            last = rel.clone();
            if keep_state {
                let tmp = c.out.join(".motionbox-state.tmp");
                if fs::write(&tmp, &last).is_ok() {
                    let _ = fs::rename(&tmp, &state);
                }
            }
            idle_since = Instant::now();
        }
        if !c.watch {
            break;
        }
        // camera stopped: do not keep a period open forever
        if group.is_open() && idle_since.elapsed() > Duration::from_secs(c.settle + 1800) {
            out.close(group.flush());
            prev_end = None;
        }
        std::thread::sleep(Duration::from_secs(c.poll));
    }
    out.close(group.flush());
}
