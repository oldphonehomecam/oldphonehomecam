//! The recaps' command line.

use std::fs;
use std::path::Path;
use std::sync::Mutex;

use jiff::civil::Date;
use jiff::Timestamp;
use shared::home_time;

use crate::actions::recaps::build_missing::run_once;
use crate::actions::recaps::by_hand::{add, to_files};
use crate::adapters::open_store::open_store;
use crate::adapters::programs::end_with_parent;
use crate::config::recaps::RECAPS_USAGE;
use crate::config::store::{home_id, store_dir};

/// Command-line entrypoint for the `recaps` role (`homecamd recaps`).
pub fn cli_main(args: &[String]) {
    use shared::command_line::die;
    let open = |dir: &Path| Mutex::new(open_store(dir));
    let arg = |i: usize| args.get(i).cloned().unwrap_or_else(|| die(RECAPS_USAGE));
    match args.first().map(String::as_str) {
        Some("build") => {
            let [store, home_id, camera, date, tz, out] = [1, 2, 3, 4, 5, 6].map(arg);
            fs::create_dir_all(&out).unwrap_or_else(|e| die(&e.to_string()));
            to_files(
                &open(Path::new(&store)),
                &home_id,
                &camera,
                &date,
                &tz,
                &std::path::PathBuf::from(out),
            )
            .unwrap_or_else(|e| die(&e.to_string()));
        }
        Some("add") => {
            let [store, home_id, camera, date, tz, dir] = [1, 2, 3, 4, 5, 6].map(arg);
            add(
                &open(Path::new(&store)),
                &home_id,
                &camera,
                &date,
                &tz,
                &std::path::PathBuf::from(dir),
            )
            .unwrap_or_else(|e| die(&e.to_string()));
        }
        Some("once") if args.len() == 1 => {
            platform::lowest_priority();
            let (store, home_id) = (open(&store_dir(RECAPS_USAGE)), home_id(RECAPS_USAGE));
            if store
                .lock()
                .expect("store lock")
                .get("in_charge")
                .ok()
                .flatten()
                .as_deref()
                == Some("0")
            {
                return;
            }
            let tz = store
                .lock()
                .expect("store lock")
                .get("home_tz")
                .ok()
                .flatten()
                .unwrap_or_default();
            if let Err(e) = run_once(&store, &home_id, &home_time::zone(&tz), Timestamp::now()) {
                die(&e.to_string());
            }
        }
        Some("once") => {
            let [store, home_id, tz] = [1, 2, 3].map(arg);
            let zone = home_time::zone(&tz);
            let now = match args.get(4) {
                Some(d) => d.parse::<Date>().and_then(|d| d.to_zoned(zone.clone())).map_or_else(
                    |e| die(&e.to_string()),
                    |z| z.timestamp() + jiff::SignedDuration::from_hours(12),
                ),
                None => Timestamp::now(),
            };
            run_once(&open(Path::new(&store)), &home_id, &zone, now).unwrap_or_else(|e| die(&e.to_string()));
        }
        None => {
            platform::lowest_priority();
            end_with_parent(|| std::process::exit(0));
            let (store, home_id) = (open(&store_dir(RECAPS_USAGE)), home_id(RECAPS_USAGE));
            eprintln!("homecamd recaps: day recaps for home {home_id}");
            loop {
                if store
                    .lock()
                    .expect("store lock")
                    .get("in_charge")
                    .ok()
                    .flatten()
                    .as_deref()
                    == Some("0")
                {
                    std::thread::sleep(std::time::Duration::from_secs(60));
                    continue;
                }
                let tz = store
                    .lock()
                    .expect("store lock")
                    .get("home_tz")
                    .ok()
                    .flatten()
                    .unwrap_or_default();
                if let Err(e) = run_once(&store, &home_id, &home_time::zone(&tz), Timestamp::now()) {
                    eprintln!("homecamd recaps: {e}");
                }
                std::thread::sleep(std::time::Duration::from_secs(600));
            }
        }
        _ => die(RECAPS_USAGE),
    }
}
