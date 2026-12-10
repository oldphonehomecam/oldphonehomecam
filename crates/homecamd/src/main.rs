//! homecamd: the camera daemon.
//!
//! live:   runs the recorder (HOMECAM_RECORD_CMD) with HOMECAM_TAP=1, so it also writes the
//!         camera's own MJPEG frames to stdout (stream copy, free). 2 frames per second are
//!         decoded at 1/4 scale in-process and analyzed; periods are written as they end.
//! replay: the same analysis over recorded files, for tests and the gold-set evaluation.

mod analysis;
mod image;
mod mjpeg;
mod pieces;

use std::env;
use std::io::{ErrorKind, Read};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::thread;
use std::time::{Duration, Instant};

use analysis::Analyzer;
use detect::Params;
use mjpeg::Splitter;
use store::clock;

const USAGE: &str = "usage:
  homecamd live
      run the recorder and analyze its stream. Environment:
        OUT_DIR             recordings folder (segments)
        EVENTS_DIR          periods folder (default: OUT_DIR-events)
        HOMECAM_RECORD_CMD  the recorder; with HOMECAM_TAP=1 it must write the camera's MJPEG to stdout
        STORE_DIR           piece store (default: OUT_DIR/../store); SITE (default home),
                            CAM_NAME (default kitchen) and CAM_LABEL name this camera in it
  homecamd replay [--from NAME] [--to NAME] [--store DIR] <recordings dir> <out dir>
      run the same analysis over recorded segments (needs ffmpeg on PATH)";

static STOPPING: AtomicBool = AtomicBool::new(false);

extern "C" {
    fn signal(sig: i32, handler: extern "C" fn(i32)) -> usize;
}
extern "C" fn on_term(_: i32) {
    STOPPING.store(true, Ordering::SeqCst); // the recorder gets the signal too; its stream then ends
}

fn die(msg: &str) -> ! {
    eprintln!("homecamd: {msg}");
    std::process::exit(2)
}

fn need_env(k: &str) -> String {
    env::var(k).unwrap_or_else(|_| die(&format!("{k} is not set\n\n{USAGE}")))
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("live") => live(),
        Some("replay") => replay(&args[1..]),
        _ => die(USAGE),
    }
}

fn live() {
    let rec = PathBuf::from(need_env("OUT_DIR"));
    let out = env::var("EVENTS_DIR").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from(format!("{}-events", rec.display())));
    let cmd = need_env("HOMECAM_RECORD_CMD");
    unsafe {
        signal(15, on_term);
        signal(2, on_term);
    }
    let mut child = Command::new(&cmd)
        .env("HOMECAM_TAP", "1")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap_or_else(|e| die(&format!("cannot start {cmd}: {e}")));
    let mut stream = child.stdout.take().unwrap();
    let _ = std::fs::create_dir_all(&out);

    // analysis runs beside the reader; the reader must never block the recorder, so frames go
    // through a 2-slot queue and are dropped (from analysis only) if it ever falls behind
    let params = Params::default();
    let fps = params.fps;
    let every = Duration::from_secs_f64(1.0 / fps);
    let (tx, rx) = mpsc::sync_channel::<(Arc<Vec<u8>>, f64)>(2);
    let store = env::var("STORE_DIR").map(PathBuf::from).unwrap_or_else(|_| rec.parent().unwrap_or(&rec).join("store"));
    let sink = open_sink(&store, &rec);
    let worker = thread::spawn(move || {
        let mut a = Analyzer::new(params, out, rec);
        a.sink = sink;
        for (jpeg, t) in rx {
            a.frame(jpeg, t);
        }
        a.flush();
    });

    let mut split = Splitter::new();
    let mut buf = vec![0u8; 1 << 16];
    let (mut due, mut report) = (Instant::now(), Instant::now());
    let (mut seen, mut sent, mut dropped, mut started) = (0u64, 0u64, 0u64, false);
    loop {
        let n = match stream.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            Err(_) => break,
        };
        split.push(&buf[..n], |frame| {
            seen += 1;
            let now = Instant::now();
            if now < due {
                return;
            }
            // next frame half a second after this one's slot; resync after a stall
            due = if now.duration_since(due) > every { now + every } else { due + every };
            match tx.try_send((Arc::new(frame.to_vec()), clock::now())) {
                Ok(()) => sent += 1,
                Err(_) => dropped += 1,
            }
            if !started {
                started = true;
                eprintln!("homecamd: camera frames arriving; analyzing {fps} per second");
            }
        });
        if report.elapsed() > Duration::from_secs(3600) {
            eprintln!("homecamd: last hour: {seen} camera frames, {sent} analyzed, {dropped} dropped");
            (seen, sent, dropped, report) = (0, 0, 0, Instant::now());
        }
    }
    drop(tx);
    let _ = worker.join();
    let status = child.wait();
    if STOPPING.load(Ordering::SeqCst) {
        return;
    }
    die(&format!("recorder ended ({status:?}); exiting so the service restarts"));
}

/// The piece store for this camera, named by SITE, CAM_NAME and CAM_LABEL.
fn open_sink(store: &std::path::Path, rec: &std::path::Path) -> Option<pieces::Sink> {
    let var = |k: &str, d: &str| env::var(k).ok().filter(|v| !v.is_empty()).unwrap_or(d.into());
    let (site, camera) = (var("SITE", "home"), var("CAM_NAME", "kitchen"));
    match pieces::Sink::open(store, &site, &camera, &var("CAM_LABEL", &camera), rec) {
        Ok(s) => {
            eprintln!("homecamd: storing pieces in {} as {site}/{camera}", store.display());
            Some(s)
        }
        Err(e) => {
            eprintln!("homecamd: piece store {} unavailable ({e}); periods go to the events folder only", store.display());
            None
        }
    }
}

fn replay(args: &[String]) {
    let (mut from, mut to, mut pos, mut store) = (String::new(), String::new(), vec![], None);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--from" => from = it.next().cloned().unwrap_or_default(),
            "--to" => to = it.next().cloned().unwrap_or_default(),
            "--store" => store = it.next().map(PathBuf::from),
            _ => pos.push(PathBuf::from(a)),
        }
    }
    let [rec, out] = &pos[..] else { die(USAGE) };
    let mut files: Vec<String> = std::fs::read_dir(rec)
        .unwrap_or_else(|e| die(&format!("{}: {e}", rec.display())))
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(".mp4") && !n.contains(".live.") && n.as_str() >= from.as_str() && (to.is_empty() || n.as_str() < to.as_str()))
        .collect();
    files.sort();
    let params = Params::default();
    let fps = params.fps;
    std::fs::create_dir_all(out).unwrap_or_else(|e| die(&format!("{}: {e}", out.display())));
    let mut a = Analyzer::new(params, out.clone(), rec.clone());
    a.sink = store.and_then(|s| open_sink(&s, rec));
    for name in &files {
        let Some(t0) = clock::name_time(name) else {
            eprintln!("homecamd: {name}: no date in the name, skipped");
            continue;
        };
        // the recorded video turned back into a camera-like MJPEG stream at the analysis rate
        let mut child = Command::new(env::var("FFMPEG").unwrap_or("ffmpeg".into()))
            .args(["-v", "error", "-nostdin", "-threads", "1", "-i"])
            .arg(rec.join(name))
            .args(["-an", "-vf", &format!("fps={fps}"), "-c:v", "mjpeg", "-q:v", "3", "-f", "mjpeg", "pipe:1"])
            .stdout(Stdio::piped())
            .spawn()
            .unwrap_or_else(|e| die(&format!("cannot run ffmpeg: {e}")));
        let mut stream = child.stdout.take().unwrap();
        let (mut split, mut buf, mut n) = (Splitter::new(), vec![0u8; 1 << 16], 0u64);
        let before = a.periods;
        while let Ok(k) = stream.read(&mut buf) {
            if k == 0 {
                break;
            }
            split.push(&buf[..k], |frame| {
                a.frame(Arc::new(frame.to_vec()), t0 + n as f64 / fps);
                n += 1;
            });
        }
        let _ = child.wait();
        eprintln!("homecamd: {name}: {n} frames, {} periods", a.periods - before);
    }
    a.flush();
}
