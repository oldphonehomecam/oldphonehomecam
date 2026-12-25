//! homecamd-recaps: the day recaps (recaps), its own low-priority process next to the agent,
//! sharing the home's store: a picture and a 10 s video per camera and finished day.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

use homecamd::common::cli::{die, need_env, open_store};
use homecamd::common::marks::zone;
use homecamd::recaps;
use store::db::Store;

const USAGE: &str = "usage:
  homecamd-recaps
      every 10 minutes, build the recaps of finished days that lack one, at low priority.
      Environment: STORE_DIR, SITE and INDEX_FILE (as the agent's)
  homecamd-recaps build <store dir> <site> <camera> <YYYY-MM-DD> <time zone> <out dir>
      build one day's recap (recap.jpg, recap.mp4) into a folder, for trying it out
  homecamd-recaps once <store dir> <site> <time zone> [YYYY-MM-DD]
      one pass now (as if that day were today)
  homecamd-recaps add <store dir> <site> <camera> <YYYY-MM-DD> <time zone> <dir>
      add a recap made elsewhere (dir/recap.jpg, dir/recap.mp4) for a day from before the
      store (e.g. built from old recordings)";

fn open(path: &str) -> Mutex<Store> {
    Mutex::new(open_store(Path::new(path)))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = |i: usize| args.get(i).cloned().unwrap_or_else(|| die(USAGE));
    match args.first().map(String::as_str) {
        Some("build") => {
            let [store, site, camera, date, tz, out] = [1, 2, 3, 4, 5, 6].map(arg);
            std::fs::create_dir_all(&out).unwrap_or_else(|e| die(&e.to_string()));
            recaps::to_files(&open(&store), &site, &camera, &date, &tz, &PathBuf::from(out)).unwrap_or_else(|e| die(&e.to_string()));
        }
        Some("add") => {
            let [store, site, camera, date, tz, dir] = [1, 2, 3, 4, 5, 6].map(arg);
            recaps::add(&open(&store), &site, &camera, &date, &tz, &PathBuf::from(dir)).unwrap_or_else(|e| die(&e.to_string()));
        }
        Some("once") => {
            let [store, site, tz] = [1, 2, 3].map(arg);
            let zone = zone(&tz);
            let now = match args.get(4) {
                Some(d) => d.parse::<jiff::civil::Date>().and_then(|d| d.to_zoned(zone.clone())).map_or_else(|e| die(&e.to_string()), |z| z.timestamp() + jiff::SignedDuration::from_hours(12)),
                None => jiff::Timestamp::now(),
            };
            recaps::run_once(&open(&store), &site, &zone, now).unwrap_or_else(|e| die(&e.to_string()));
        }
        None => {
            // recording and the agent come first: lowest CPU priority, for this process and
            // the ffmpeg it starts
            // SAFETY: a plain system call on this process
            unsafe { libc::setpriority(libc::PRIO_PROCESS, 0, 19) };
            let (store, site) = (open(&need_env("STORE_DIR", USAGE)), need_env("SITE", USAGE));
            eprintln!("homecamd-recaps: day recaps for site {site}");
            loop {
                // in a home with several computers, the one in charge makes them
                if store.lock().expect("store lock").get("in_charge").ok().flatten().as_deref() == Some("0") {
                    std::thread::sleep(Duration::from_secs(60));
                    continue;
                }
                // the home's time zone as the agent keeps it, else this machine's
                let tz = store.lock().expect("store lock").get("site_tz").ok().flatten().unwrap_or_default();
                if let Err(e) = recaps::run_once(&store, &site, &zone(&tz), jiff::Timestamp::now()) {
                    eprintln!("homecamd-recaps: {e}");
                }
                std::thread::sleep(Duration::from_secs(600));
            }
        }
        _ => die(USAGE),
    }
}
