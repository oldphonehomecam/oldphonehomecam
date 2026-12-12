//! homecamd: the camera daemon.
//!
//! live:   runs the recorder (HOMECAM_RECORD_CMD) with HOMECAM_TAP=1, so it also writes the
//!         camera's own MJPEG frames to stdout (stream copy, free). 2 frames per second are
//!         decoded at 1/4 scale in-process and analyzed; periods are written as they end.
//! replay: the same analysis over recorded files, for tests and the gold-set evaluation.

mod acme;
mod agent;
mod analysis;
mod auth;
mod live;
mod pieces;
mod recap;
mod rtc;
mod server;
mod sync;
mod tail;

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
use homecamd::mjpeg::Splitter;
use homecamd::image;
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
      run the same analysis over recorded segments (needs ffmpeg on PATH)
  homecamd recap <store dir> <site> <camera> <YYYY-MM-DD> <time zone> <out dir>
      build one day's recap (recap.jpg, recap.mp4) into a folder, for trying it out
  homecamd recaps <store dir> <site> <time zone> [YYYY-MM-DD]
      build the recaps the agent would build now (as if that day were today)
  homecamd recap-add <store dir> <site> <camera> <YYYY-MM-DD> <time zone> <dir>
      add a recap made elsewhere (dir/recap.jpg, dir/recap.mp4) for a day from before the
      store, e.g. from old recordings: `replay --store <scratch>`, then `recap <scratch> ...`
  homecamd agent password
      set the owner password on an agent without a server (reads it from stdin; STORE_DIR)
  homecamd agent
      the site's store on the LAN. Environment: STORE_DIR, SITE, SERVER_URL (https://host) and
      AGENT_TOKEN (from `homecamd server add-site`; without them, LAN only), SERVER_CA (optional
      extra CA, PEM), AGENT_HTTP (e.g. 0.0.0.0:8766: the viewer on the LAN over HTTP),
      AGENT_HTTPS (e.g. 0.0.0.0:8767: the whole app, cameras too, self-signed) with
      WEB_DIR, CAM_NAME and OUT_DIR (a recorder on this machine, for its live view)
  homecamd server run
      the remote server. Environment: STORE_DIR, WEB_DIR (the web app), HTTP_ADDR (e.g.
      0.0.0.0:80), HTTPS_ADDR (e.g. 0.0.0.0:443) with TLS_CERT and TLS_KEY files, or
      ACME_DOMAINS (host,v4.host,v6.host) and ACME_EMAIL [ACME_DIRECTORY, ACME_ROOT];
      TRUST_PROXY=1 behind a reverse proxy
  homecamd server add-site <name> [time zone]   prints SITE and AGENT_TOKEN for its agent
  homecamd server password                      sets the owner password (read from stdin)
  homecamd server totp                          turns on the second factor; prints its secret
  homecamd server sites                         lists sites";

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
        Some("recap") => {
            let [store, site, camera, date, tz, out] = [1, 2, 3, 4, 5, 6].map(|i| args.get(i).cloned().unwrap_or_else(|| die("usage: homecamd recap <store> <site> <camera> <YYYY-MM-DD> <tz> <out>")));
            let st = std::sync::Mutex::new(store::db::Store::open(&PathBuf::from(store)).unwrap_or_else(|e| die(&e.to_string())));
            std::fs::create_dir_all(&out).unwrap_or_else(|e| die(&e.to_string()));
            recap::to_files(&st, &site, &camera, &date, &tz, &PathBuf::from(out)).unwrap_or_else(|e| die(&e.to_string()));
        }
        Some("recap-add") => {
            let [store, site, camera, date, tz, dir] = [1, 2, 3, 4, 5, 6].map(|i| args.get(i).cloned().unwrap_or_else(|| die("usage: homecamd recap-add <store> <site> <camera> <YYYY-MM-DD> <tz> <dir>")));
            let st = std::sync::Mutex::new(store::db::Store::open(&PathBuf::from(store)).unwrap_or_else(|e| die(&e.to_string())));
            recap::add(&st, &site, &camera, &date, &tz, &PathBuf::from(dir)).unwrap_or_else(|e| die(&e.to_string()));
        }
        Some("recaps") => {
            let [store, site, tz] = [1, 2, 3].map(|i| args.get(i).cloned().unwrap_or_else(|| die("usage: homecamd recaps <store> <site> <tz> [YYYY-MM-DD]")));
            let zone = recap::zone(&tz);
            let now = match args.get(4) {
                Some(d) => d.parse::<jiff::civil::Date>().and_then(|d| d.to_zoned(zone.clone())).map(|z| z.timestamp() + jiff::SignedDuration::from_hours(12)).unwrap_or_else(|e| die(&e.to_string())),
                None => jiff::Timestamp::now(),
            };
            let st = std::sync::Mutex::new(store::db::Store::open(&PathBuf::from(store)).unwrap_or_else(|e| die(&e.to_string())));
            recap::run_once(&st, &site, &zone, now).unwrap_or_else(|e| die(&e.to_string()));
        }
        Some("agent") if args.get(1).map(String::as_str) == Some("password") => {
            // a home without a server: its owner password lives on the agent (a server, once
            // linked, replaces it with the server's)
            let pw = read_password();
            let mut st = store::db::Store::open(&PathBuf::from(need_env("STORE_DIR"))).unwrap_or_else(|e| die(&e.to_string()));
            st.set("owner", &auth::hash_password(&pw)).unwrap_or_else(|e| die(&e.to_string()));
            eprintln!("homecamd: owner password set on this agent (restart it to apply to open sessions)");
        }
        Some("agent") => {
            let opt = |k: &str| env::var(k).ok().filter(|v| !v.is_empty());
            let cfg = agent::Config {
                store: PathBuf::from(need_env("STORE_DIR")),
                site: need_env("SITE"),
                server: opt("SERVER_URL").map(|u| (u, need_env("AGENT_TOKEN"))),
                ca: opt("SERVER_CA").map(PathBuf::from),
                http: opt("AGENT_HTTP").map(|v| v.parse().unwrap_or_else(|e| die(&format!("AGENT_HTTP: {e}")))),
                https: opt("AGENT_HTTPS").map(|v| v.parse().unwrap_or_else(|e| die(&format!("AGENT_HTTPS: {e}")))),
                web: opt("WEB_DIR").map(PathBuf::from),
                local: opt("CAM_NAME").zip(opt("OUT_DIR")).map(|(c, d)| (c, PathBuf::from(d))),
            };
            if let Err(e) = runtime().block_on(agent::run(cfg)) {
                die(&e.to_string());
            }
        }
        Some("server") => server_cmd(&args[1..]),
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

/// Wall-clock time, seconds since 1970.
pub fn unix() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Wall-clock time, milliseconds since 1970 (UTC, as pieces and cameras store it).
pub fn now_ms() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0)
}

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build().expect("tokio runtime")
}

fn server_cmd(args: &[String]) {
    let path = PathBuf::from(need_env("STORE_DIR"));
    let opt = |k: &str| env::var(k).ok().filter(|v| !v.is_empty());
    match args.first().map(String::as_str) {
        Some("run") => {
            let addr = |k: &str| opt(k).map(|v| v.parse().unwrap_or_else(|e| die(&format!("{k}: {e}"))));
            let acme = opt("ACME_DOMAINS").map(|d| acme::Acme {
                domains: d.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect(),
                email: opt("ACME_EMAIL"),
                directory: opt("ACME_DIRECTORY").unwrap_or(instant_acme::LetsEncrypt::Production.url().to_string()),
                root: opt("ACME_ROOT").map(PathBuf::from),
                dir: path.join("acme"),
            });
            let cfg = server::Config {
                store: path.clone(),
                web: opt("WEB_DIR").map(PathBuf::from),
                http: addr("HTTP_ADDR"),
                https: addr("HTTPS_ADDR"),
                cert: opt("TLS_CERT").zip(opt("TLS_KEY")).map(|(c, k)| (PathBuf::from(c), PathBuf::from(k))),
                acme,
                trust_proxy: opt("TRUST_PROXY").is_some_and(|v| v == "1"),
            };
            if let Err(e) = runtime().block_on(server::run(cfg)) {
                die(&e.to_string());
            }
        }
        Some("add-site") => {
            let name = args.get(1).cloned().unwrap_or_else(|| die("usage: homecamd server add-site <name> [time zone]"));
            let tz = args.get(2).cloned().unwrap_or("UTC".into());
            let mut st = server::open_store(&path).unwrap_or_else(|e| die(&e.to_string()));
            let slug: String = name.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
            let slug = slug.trim_matches('-').to_string();
            let base = if slug.is_empty() { "site".to_string() } else { slug };
            let taken = |id: &str| st.get(&format!("site:{id}")).ok().flatten().is_some();
            let id = (1..).map(|n| if n == 1 { base.clone() } else { format!("{base}-{n}") }).find(|id| !taken(id)).expect("a free id");
            let token = auth::token();
            let rec = server::SiteRec { name: name.clone(), tz, token_hash: auth::token_hash(&token), discoverable: true };
            st.set(&format!("site:{id}"), &serde_json::to_string(&rec).expect("site serializes")).unwrap_or_else(|e| die(&e.to_string()));
            println!("# agent settings for {name} (homecam.env on the agent machine)\nSITE={id}\nAGENT_TOKEN={token}");
        }
        Some("password") => {
            let pw = read_password();
            let mut st = server::open_store(&path).unwrap_or_else(|e| die(&e.to_string()));
            st.set("owner", &auth::hash_password(&pw)).unwrap_or_else(|e| die(&e.to_string()));
            eprintln!("homecamd: owner password set (agents get it on their next connection)");
        }
        Some("totp") => {
            let secret = auth::base32(&auth::random::<20>());
            let mut st = server::open_store(&path).unwrap_or_else(|e| die(&e.to_string()));
            st.set("totp", &secret).unwrap_or_else(|e| die(&e.to_string()));
            println!("secret: {secret}\nadd to an authenticator app: otpauth://totp/homecam:owner?secret={secret}&issuer=homecam");
        }
        Some("sites") => {
            let st = server::open_store(&path).unwrap_or_else(|e| die(&e.to_string()));
            for (k, v) in st.get_prefix("site:").unwrap_or_default() {
                let r: serde_json::Value = serde_json::from_str(&v).unwrap_or_default();
                println!("{}\t{}\t{}", k.trim_start_matches("site:"), r["name"].as_str().unwrap_or(""), r["tz"].as_str().unwrap_or(""));
            }
        }
        _ => die(USAGE),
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

/// The owner password from stdin: one line, at least 10 characters.
fn read_password() -> String {
    let mut pw = String::new();
    std::io::stdin().read_line(&mut pw).unwrap_or_else(|e| die(&e.to_string()));
    let pw = pw.trim_end_matches(['\n', '\r']).to_string();
    if pw.len() < 10 {
        die("use at least 10 characters");
    }
    pw
}
