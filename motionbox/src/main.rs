//! motionbox: find the periods with movement in recorded video, and save one picture per period.
//!
//! ffmpeg decodes each file to tiny grayscale frames (2 fps, 320x184). The frame is cut into
//! 8x8 blocks, and each block is compared with a background model by *structure* rather
//! than brightness:
//!   - textured blocks: zero-mean normalized correlation, which ignores gain and offset, so
//!     lamps, sun, clouds and auto-exposure do not count as change;
//!   - flat blocks: mean difference after a *local* gain (median brightness ratio of the
//!     5x5 neighbourhood), so uneven light (a lamp in one corner) does not count either.
//! A block "changed" differs from the background; it "moves" if it also differs from the
//! previous frame. A period needs some frames with movement, so a light switching on (one
//! frame of movement, then a static difference) is logged as "light", not as an event.
//! Static differences are absorbed into the background after --absorb seconds. Blocks that
//! flicker on their own (clocks burned into the picture, LEDs, screens) are muted.

use std::collections::VecDeque;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const W: usize = 320; // analysis size
const H: usize = 184;
const B: usize = 8; // block size
const GW: usize = W / B;
const GH: usize = H / B;
const NB: usize = GW * GH;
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
    masks: Vec<[f32; 4]>,
    fps: f64,
    gap: f64,
    min_moving: u32,
    min_blocks: usize,
    absorb: u32,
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
        masks: vec![],
        fps: 2.0,
        gap: 15.0,
        min_moving: 3,
        min_blocks: 2,
        absorb: 10,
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
            "--fps" => c.fps = val(&mut a, &k),
            "--gap" => c.gap = val(&mut a, &k),
            "--min-moving" => c.min_moving = val(&mut a, &k),
            "--min-blocks" => c.min_blocks = val(&mut a, &k),
            "--absorb" => c.absorb = val(&mut a, &k),
            "--ffmpeg" => c.ffmpeg = val(&mut a, &k),
            "--mask" => {
                let s: String = val(&mut a, &k);
                let v: Vec<f32> = s.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                if v.len() != 4 {
                    die("--mask wants x,y,w,h as fractions, e.g. 0,0,0.3,0.08")
                }
                c.masks.push([v[0], v[1], v[2], v[3]]);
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

// ---------- time (local wall-clock seconds; std has no calendar) ----------

fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let doy = (153 * ((m + 9) % 12) + 2) / 5 + d - 1;
    era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468
}

fn civil(t: f64) -> (i64, i64, i64, i64, i64, i64) {
    let s = t.floor() as i64;
    let (days, sod) = (s.div_euclid(86400), s.rem_euclid(86400));
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    (y, m, d, sod / 3600, sod % 3600 / 60, sod % 60)
}

fn fmt_day(t: f64) -> String {
    let (y, m, d, ..) = civil(t);
    format!("{y:04}-{m:02}-{d:02}")
}

fn fmt_time(t: f64, sep: char) -> String {
    let (.., h, mi, s) = civil(t);
    format!("{h:02}{sep}{mi:02}{sep}{s:02}")
}

/// 14 digits YYYYMMDDhhmmss from the file name, else from the last 14 digits of its path.
fn name_time(rel: &str) -> Option<f64> {
    let stem = Path::new(rel).file_stem()?.to_string_lossy().into_owned();
    let digits = |s: &str| s.chars().filter(|c| c.is_ascii_digit()).collect::<String>();
    let (ds, dp) = (digits(&stem), digits(rel));
    let cand = if ds.len() >= 14 { ds[..14].to_string() } else if dp.len() >= 14 { dp[dp.len() - 14..].to_string() } else { return None };
    let n = |r: std::ops::Range<usize>| cand[r].parse::<i64>().unwrap();
    let (y, mo, d, h, mi, s) = (n(0..4), n(4..6), n(6..8), n(8..10), n(10..12), n(12..14));
    if !(1990..2200).contains(&y) || !(1..=12).contains(&mo) || !(1..=31).contains(&d) || h > 23 || mi > 59 || s > 60 {
        return None;
    }
    Some((days_from_civil(y, mo, d) * 86400 + h * 3600 + mi * 60 + s) as f64)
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
    cmd.args(["-an", "-sn", "-dn", "-filter_threads", "1", "-vf", &format!("fps={},scale={W}:{H}:flags=area,format=gray", c.fps), "-f", "rawvideo", "-"]);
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

// ---------- detection ----------

#[derive(Clone, Copy, Default)]
struct Bs {
    ma: f32,
    sa: f32,
    mb: f32,
    sb: f32,
    corr: f32,
    dsd: f32, // std of (a - b) with the mean removed
}

fn block_stats(a: &[f32], b: &[f32], out: &mut [Bs]) {
    let n = (B * B) as f64;
    for by in 0..GH {
        for bx in 0..GW {
            let (mut sa, mut sb, mut saa, mut sbb, mut sab) = (0f64, 0f64, 0f64, 0f64, 0f64);
            for y in by * B..(by + 1) * B {
                let r = y * W + bx * B;
                for (&p, &q) in a[r..r + B].iter().zip(&b[r..r + B]) {
                    let (p, q) = (p as f64, q as f64);
                    sa += p;
                    sb += q;
                    saa += p * p;
                    sbb += q * q;
                    sab += p * q;
                }
            }
            let (ma, mb) = (sa / n, sb / n);
            let (va, vb, cov) = ((saa / n - ma * ma).max(0.0), (sbb / n - mb * mb).max(0.0), sab / n - ma * mb);
            let corr = if va > 0.0 && vb > 0.0 { cov / (va * vb).sqrt() } else { 0.0 };
            out[by * GW + bx] = Bs {
                ma: ma as f32,
                sa: va.sqrt() as f32,
                mb: mb as f32,
                sb: vb.sqrt() as f32,
                corr: corr as f32,
                dsd: (va + vb - 2.0 * cov).max(0.0).sqrt() as f32,
            };
        }
    }
}

/// Per block, the median brightness ratio a/b over its 5x5 neighbourhood: the local light change.
fn local_gain(s: &[Bs], out: &mut [f32]) {
    let ratio: Vec<f32> = s.iter().map(|b| (b.ma + 4.0) / (b.mb + 4.0)).collect();
    let mut win = Vec::with_capacity(25);
    for by in 0..GH {
        for bx in 0..GW {
            win.clear();
            for y in by.saturating_sub(2)..(by + 3).min(GH) {
                for x in bx.saturating_sub(2)..(bx + 3).min(GW) {
                    win.push(ratio[y * GW + x]);
                }
            }
            win.sort_by(|p, q| p.total_cmp(q));
            out[by * GW + bx] = win[win.len() / 2].clamp(0.1, 10.0);
        }
    }
}

/// Is block a different from block b, allowing for light change g and noise n?
fn differs(s: &Bs, g: f32, n: f32) -> bool {
    let tex = (3.0 * n).max(4.0); // below this std a block has no usable structure
    let expect = g * s.sb; // b's contrast under a's light
    match (s.sa >= tex, expect >= tex) {
        (true, true) => s.corr < 0.5,                                      // same texture?
        (false, false) => (s.ma - g * s.mb).abs() > (4.0 * n).max(12.0).max(0.25 * s.ma.max(g * s.mb)), // same tone?
        _ => s.sa > 2.5 * expect.max(tex) || expect > 2.5 * s.sa.max(tex), // texture appeared or vanished
    }
}

struct Comp {
    blocks: Vec<usize>,
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
}

fn components(mask: &[bool], min: usize) -> Vec<Comp> {
    let mut seen = vec![false; NB];
    let mut res = vec![];
    for start in 0..NB {
        if !mask[start] || seen[start] {
            continue;
        }
        seen[start] = true;
        let mut c = Comp { blocks: vec![], x0: GW, y0: GH, x1: 0, y1: 0 };
        let mut stack = vec![start];
        while let Some(i) = stack.pop() {
            let (x, y) = (i % GW, i / GW);
            c.blocks.push(i);
            (c.x0, c.y0, c.x1, c.y1) = (c.x0.min(x), c.y0.min(y), c.x1.max(x), c.y1.max(y));
            for ny in y.saturating_sub(1)..(y + 2).min(GH) {
                for nx in x.saturating_sub(1)..(x + 2).min(GW) {
                    let j = ny * GW + nx;
                    if mask[j] && !seen[j] {
                        seen[j] = true;
                        stack.push(j);
                    }
                }
            }
        }
        if c.blocks.len() >= min {
            res.push(c);
        }
    }
    res
}

#[derive(Clone, Default)]
struct Frame {
    active: bool,       // something differs from the background
    moving: bool,       // ...and it is moving right now
    blocks: usize,      // blocks in the changed areas
    frac: f32,          // share of the watched frame that changed
    boxes: Vec<[usize; 4]>, // changed areas, block coordinates x0,y0,x1,y1
}

struct Det {
    bg: Vec<f32>,
    prev: Vec<f32>,
    cur: Vec<f32>,
    frames: u64,
    noise: f32,
    still: Vec<u32>,
    flicker: Vec<f32>,
    activity: Vec<f32>,
    auto_mask: Vec<bool>,
    user_mask: Vec<bool>,
    s_bg: Vec<Bs>,
    s_prev: Vec<Bs>,
    g_bg: Vec<f32>,
    g_prev: Vec<f32>,
    warmup: u64,
    min_blocks: usize,
    absorb: u32,
    slow_alpha: f32,
}

impl Det {
    fn new(c: &Cfg) -> Det {
        let mut user_mask = vec![false; NB];
        for m in &c.masks {
            let (x0, y0) = ((m[0] * GW as f32) as usize, (m[1] * GH as f32) as usize);
            let (x1, y1) = ((((m[0] + m[2]) * GW as f32).ceil() as usize).min(GW), (((m[1] + m[3]) * GH as f32).ceil() as usize).min(GH));
            for y in y0..y1 {
                for x in x0..x1 {
                    user_mask[y * GW + x] = true;
                }
            }
        }
        Det {
            bg: vec![0.0; W * H],
            prev: vec![0.0; W * H],
            cur: vec![0.0; W * H],
            frames: 0,
            noise: 2.0,
            still: vec![0; NB],
            flicker: vec![0.0; NB],
            activity: vec![0.0; NB],
            auto_mask: vec![false; NB],
            user_mask,
            s_bg: vec![Bs::default(); NB],
            s_prev: vec![Bs::default(); NB],
            g_bg: vec![1.0; NB],
            g_prev: vec![1.0; NB],
            warmup: (c.fps * 15.0) as u64,
            min_blocks: c.min_blocks,
            absorb: (c.absorb as f64 * c.fps).max(1.0) as u32,
            slow_alpha: (1.0 / (c.fps * 7200.0)) as f32, // ~2 h memory for "always busy" areas
        }
    }

    fn push(&mut self, gray: &[u8]) -> Frame {
        for (d, &s) in self.cur.iter_mut().zip(gray) {
            *d = s as f32;
        }
        self.frames += 1;
        if self.frames == 1 {
            self.bg.copy_from_slice(&self.cur);
            self.prev.copy_from_slice(&self.cur);
            return Frame::default();
        }
        block_stats(&self.cur, &self.bg, &mut self.s_bg);
        block_stats(&self.cur, &self.prev, &mut self.s_prev);
        local_gain(&self.s_bg, &mut self.g_bg);
        local_gain(&self.s_prev, &mut self.g_prev);

        // sensor noise: median frame-to-frame residual (most blocks are still)
        let mut d: Vec<f32> = self.s_prev.iter().map(|s| s.dsd / std::f32::consts::SQRT_2).collect();
        d.sort_by(|p, q| p.total_cmp(q));
        self.noise = 0.9 * self.noise + 0.1 * d[NB / 2];

        let n = self.noise;
        let mov_raw: Vec<bool> = (0..NB).map(|b| differs(&self.s_prev[b], self.g_prev[b], n)).collect();
        let mut chg = vec![false; NB];
        let mut mov = vec![false; NB];
        let mut watched_n = 0;
        for b in 0..NB {
            // mute blocks that keep changing alone (burned-in clocks, LEDs) or all day (screens, trees)
            let (x, y) = (b % GW, b / GW);
            let mut neigh = 0;
            for ny in y.saturating_sub(1)..(y + 2).min(GH) {
                for nx in x.saturating_sub(1)..(x + 2).min(GW) {
                    neigh += (ny * GW + nx != b && mov_raw[ny * GW + nx]) as u32;
                }
            }
            let lone = (mov_raw[b] && neigh <= 1) as u32 as f32;
            self.flicker[b] += (lone - self.flicker[b]) / 60.0;
            self.activity[b] += (mov_raw[b] as u32 as f32 - self.activity[b]) * self.slow_alpha;
            let m = &mut self.auto_mask[b];
            if !*m && (self.flicker[b] > 0.35 || self.activity[b] > 0.5) {
                *m = true;
            } else if *m && self.flicker[b] < 0.1 && self.activity[b] < 0.3 {
                *m = false;
            }
            let watched = !self.user_mask[b] && !self.auto_mask[b];
            watched_n += watched as usize;
            chg[b] = watched && differs(&self.s_bg[b], self.g_bg[b], n);
            mov[b] = watched && mov_raw[b];
        }

        let comps = components(&chg, self.min_blocks);
        let mut f = Frame::default();
        let mut moving_blocks = 0;
        for c in &comps {
            f.blocks += c.blocks.len();
            moving_blocks += c.blocks.iter().filter(|&&b| mov[b]).count();
            f.boxes.push([c.x0, c.y0, c.x1, c.y1]);
        }
        f.frac = f.blocks as f32 / watched_n.max(1) as f32;
        f.active = !comps.is_empty();
        f.moving = moving_blocks >= self.min_blocks;

        // background: follow unchanged blocks; absorb differences that stopped moving
        for b in 0..NB {
            let (bx, by) = (b % GW, b / GW);
            let absorb = if chg[b] && !mov[b] {
                self.still[b] += 1;
                self.still[b] >= self.absorb
            } else {
                self.still[b] = 0;
                false
            };
            let alpha = if absorb { 1.0 } else if chg[b] { 0.0 } else { 0.05 };
            if absorb {
                self.still[b] = 0;
            }
            if alpha > 0.0 {
                for y in by * B..(by + 1) * B {
                    let r = y * W + bx * B;
                    for (g, &c) in self.bg[r..r + B].iter_mut().zip(&self.cur[r..r + B]) {
                        *g += alpha * (c - *g);
                    }
                }
            }
        }
        std::mem::swap(&mut self.prev, &mut self.cur);
        if self.frames <= self.warmup {
            return Frame::default();
        }
        f
    }
}

// ---------- periods ----------

struct Period {
    start: f64,
    end: f64,
    moving: u32,
    max_frac: f32,
    peak: Option<(usize, f32, Vec<[usize; 4]>, PathBuf, f64)>, // blocks, frac, boxes, file, offset
}

struct Out<'a> {
    c: &'a Cfg,
    written: u64,
}

impl Out<'_> {
    fn close(&mut self, p: Period) {
        let c = self.c;
        let secs = (p.end - p.start).round().max(1.0) as i64;
        let day = c.out.join(fmt_day(p.start));
        let row = |kind: &str, pct: f32, img: &str, src: &str, off: f64| {
            format!("{} {},{} {},{secs},{kind},{pct:.1},{},{img},{src},{off:.1}\n",
                fmt_day(p.start), fmt_time(p.start, ':'), fmt_day(p.end), fmt_time(p.end, ':'), p.moving)
        };
        let line = match &p.peak {
            Some((_, frac, boxes, file, off)) if p.moving >= c.min_moving => {
                let name = format!("{}_to_{}_{secs}s.jpg", fmt_time(p.start, '-'), fmt_time(p.end, '-'));
                let _ = fs::create_dir_all(&day);
                if !save_picture(c, file, *off, boxes, &day.join(&name)) {
                    return;
                }
                self.written += 1;
                let kind = if *frac > 0.35 { "large" } else { "motion" };
                row(kind, frac * 100.0, &name, &file.file_name().unwrap_or_default().to_string_lossy(), *off)
            }
            _ if p.max_frac > 0.3 => row("light", p.max_frac * 100.0, "", "", 0.0), // big but still: lighting
            _ => return,
        };
        let _ = fs::create_dir_all(&day);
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
            let (fx, fy) = ((b[0] * B) as f64 / W as f64, (b[1] * B) as f64 / H as f64);
            let (fw, fh) = (((b[2] - b[0] + 1) * B) as f64 / W as f64, ((b[3] - b[1] + 1) * B) as f64 / H as f64);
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
    let mut det = Det::new(&c);
    let mut out = Out { c: &c, written: 0 };
    let mut open: Option<Period> = None;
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
                if let Some(p) = open.take() {
                    out.close(p);
                }
                det = Det::new(&c);
            }
            let before = out.written;
            let started = Instant::now();
            let n = decode(&c, path, None, |i, g| {
                let off = i as f64 / c.fps;
                let t = t0 + off;
                let f = det.push(g);
                if f.active {
                    let p = open.get_or_insert(Period { start: t, end: t, moving: 0, max_frac: 0.0, peak: None });
                    p.end = t;
                    p.max_frac = p.max_frac.max(f.frac);
                    if f.moving {
                        p.moving += 1;
                        if p.peak.as_ref().map(|k| f.blocks > k.0).unwrap_or(true) {
                            p.peak = Some((f.blocks, f.frac, f.boxes, path.clone(), off));
                        }
                    }
                } else if open.as_ref().map(|p| t - p.end > c.gap).unwrap_or(false) {
                    out.close(open.take().unwrap());
                }
            });
            if n == 0 {
                eprintln!("motionbox: {rel}: no frames decoded, skipped");
            } else {
                prev_end = Some(t0 + n as f64 / c.fps);
                eprintln!("motionbox: {rel}: {:.0} min, {} periods, {:.1}s", n as f64 / c.fps / 60.0, out.written - before, started.elapsed().as_secs_f64());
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
        if open.is_some() && idle_since.elapsed() > Duration::from_secs(c.settle + 1800) {
            out.close(open.take().unwrap());
            prev_end = None;
        }
        std::thread::sleep(Duration::from_secs(c.poll));
    }
    if let Some(p) = open.take() {
        out.close(p);
    }
}
