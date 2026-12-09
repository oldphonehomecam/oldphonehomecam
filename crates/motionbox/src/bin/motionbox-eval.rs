//! Score motionbox output against a gold set of windows checked by eye.
//!
//! usage: motionbox-eval <gold.csv> <output dir> [--min-visits N] [--none DIR]... [--some DIR]...
//!   gold.csv rows: start,end,expect,note   (expect = visit | empty)
//!   output dir: a motionbox output (YYYY-MM-DD/index.csv)
//!   --none DIR: a motionbox output that must have no motion periods (e.g. a light-change clip)
//!   --some DIR: a motionbox output that must have at least one
//!   --min-visits N: how many visits must be found (default: all), i.e. the accepted baseline
//! Exit status 1 if fewer visits are found, or any empty window or --none clip has a period.

use std::fs;
use std::path::Path;

use motionbox::clock::parse_datetime;

const SLACK: f64 = 5.0; // seconds of tolerance at both ends of a window

/// Motion periods (start, end) from every YYYY-MM-DD/index.csv under `dir`.
fn periods(dir: &Path) -> Vec<(f64, f64)> {
    let mut v = vec![];
    let Ok(days) = fs::read_dir(dir) else { return v };
    for d in days.flatten() {
        let Ok(text) = fs::read_to_string(d.path().join("index.csv")) else { continue };
        for line in text.lines().skip(1) {
            let f: Vec<&str> = line.split(',').collect();
            if f.len() > 3 && f[3] != "light" {
                if let (Some(a), Some(b)) = (parse_datetime(f[0]), parse_datetime(f[1])) {
                    v.push((a, b));
                }
            }
        }
    }
    v
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (mut pos, mut none, mut some, mut min_visits) = (vec![], vec![], vec![], None);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--none" => none.extend(it.next().cloned()),
            "--some" => some.extend(it.next().cloned()),
            "--min-visits" => min_visits = it.next().and_then(|v| v.parse::<usize>().ok()),
            _ => pos.push(a.clone()),
        }
    }
    if pos.len() != 2 {
        eprintln!("usage: motionbox-eval <gold.csv> <output dir> [--min-visits N] [--none DIR]... [--some DIR]...");
        std::process::exit(2);
    }
    let gold = fs::read_to_string(&pos[0]).unwrap_or_else(|e| panic!("{}: {e}", pos[0]));
    let found = periods(Path::new(&pos[1]));
    let overlaps = |a: f64, b: f64| found.iter().any(|&(s, e)| s <= b + SLACK && e >= a - SLACK);

    let (mut visits, mut hit, mut empties, mut false_alarms) = (0, 0, 0, 0);
    let mut missed = vec![];
    for line in gold.lines().filter(|l| !l.starts_with('#') && !l.starts_with("start,")) {
        let f: Vec<&str> = line.splitn(4, ',').collect();
        let (Some(a), Some(b)) = (parse_datetime(f[0]), parse_datetime(f[1])) else { continue };
        match f[2] {
            "visit" => {
                visits += 1;
                if overlaps(a, b) { hit += 1 } else { missed.push(format!("{} {}", &f[0][11..], f.get(3).unwrap_or(&""))) }
            }
            "empty" => {
                empties += 1;
                if overlaps(a, b) { false_alarms += 1; missed.push(format!("{} FALSE ALARM {}", &f[0][11..], f.get(3).unwrap_or(&""))) }
            }
            _ => {}
        }
    }
    let need = min_visits.unwrap_or(visits);
    println!("visits found        {hit}/{visits} (need {need})");
    println!("empty windows clean {}/{empties}", empties - false_alarms);
    for m in &missed {
        println!("  miss: {m}");
    }
    let mut bad = hit < need || false_alarms > 0;
    for (dirs, want_some) in [(&none, false), (&some, true)] {
        for d in dirs.iter() {
            let n = periods(Path::new(d)).len();
            let ok = (n > 0) == want_some;
            bad |= !ok;
            let name = Path::new(d).file_name().unwrap_or_default().to_string_lossy();
            println!("{} {name}: {n} periods (want {})", if ok { "ok  " } else { "FAIL" }, if want_some { "some" } else { "none" });
        }
    }
    std::process::exit(bad as i32);
}
