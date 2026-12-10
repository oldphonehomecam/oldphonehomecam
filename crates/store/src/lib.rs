//! What every homecam program shares: wall-clock time and the period index on disk.

/// Wall-clock time as seconds since 1970-01-01 00:00 *local* (std has no calendar).
pub mod clock {
    use std::path::Path;

    pub fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
        let y = if m <= 2 { y - 1 } else { y };
        let era = if y >= 0 { y } else { y - 399 } / 400;
        let yoe = y - era * 400;
        let doy = (153 * ((m + 9) % 12) + 2) / 5 + d - 1;
        era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468
    }

    pub fn civil(t: f64) -> (i64, i64, i64, i64, i64, i64) {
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

    pub fn fmt_day(t: f64) -> String {
        let (y, m, d, ..) = civil(t);
        format!("{y:04}-{m:02}-{d:02}")
    }

    pub fn fmt_time(t: f64, sep: char) -> String {
        let (.., h, mi, s) = civil(t);
        format!("{h:02}{sep}{mi:02}{sep}{s:02}")
    }

    /// 14 digits YYYYMMDDhhmmss from the file name, else from the last 14 digits of its path.
    pub fn name_time(rel: &str) -> Option<f64> {
        let stem = Path::new(rel).file_stem()?.to_string_lossy().into_owned();
        let digits = |s: &str| s.chars().filter(|c| c.is_ascii_digit()).collect::<String>();
        let (ds, dp) = (digits(&stem), digits(&Path::new(rel).with_extension("").to_string_lossy()));
        let cand = if ds.len() >= 14 { ds[..14].to_string() } else if dp.len() >= 14 { dp[dp.len() - 14..].to_string() } else { return None };
        let n = |r: std::ops::Range<usize>| cand[r].parse::<i64>().unwrap();
        let (y, mo, d, h, mi, s) = (n(0..4), n(4..6), n(6..8), n(8..10), n(10..12), n(12..14));
        if !(1990..2200).contains(&y) || !(1..=12).contains(&mo) || !(1..=31).contains(&d) || h > 23 || mi > 59 || s > 60 {
            return None;
        }
        Some((days_from_civil(y, mo, d) * 86400 + h * 3600 + mi * 60 + s) as f64)
    }

    /// "YYYY-MM-DD HH:MM:SS" (as written in index.csv) to local seconds.
    pub fn parse_datetime(s: &str) -> Option<f64> {
        let d: Vec<i64> = s.split(|c: char| !c.is_ascii_digit()).filter(|p| !p.is_empty()).filter_map(|p| p.parse().ok()).collect();
        (d.len() == 6).then(|| (days_from_civil(d[0], d[1], d[2]) * 86400 + d[3] * 3600 + d[4] * 60 + d[5]) as f64)
    }

    #[repr(C)]
    struct Tm {
        sec: i32,
        min: i32,
        hour: i32,
        mday: i32,
        mon: i32,
        year: i32,
        wday: i32,
        yday: i32,
        isdst: i32,
        gmtoff: std::ffi::c_long, // glibc and musl both have tm_gmtoff here
        zone: *const std::ffi::c_char,
    }
    extern "C" {
        fn localtime_r(t: *const i64, out: *mut Tm) -> *mut Tm;
    }

    /// Local wall-clock seconds for a Unix time, using the system time zone (/etc/localtime).
    pub fn local(unix: f64) -> f64 {
        let t = unix.floor() as i64;
        let mut tm = Tm { sec: 0, min: 0, hour: 0, mday: 0, mon: 0, year: 0, wday: 0, yday: 0, isdst: 0, gmtoff: 0, zone: std::ptr::null() };
        let ok = unsafe { !localtime_r(&t, &mut tm).is_null() };
        unix + if ok { tm.gmtoff as f64 } else { 0.0 }
    }

    /// Local wall-clock seconds now.
    /// The Unix time (seconds) of a local wall-clock time as used in file names and by `now()`.
    /// Uses the UTC offset in effect at that moment (exact outside the hour around a DST change).
    pub fn unix(local_t: f64) -> f64 {
        let off = local(local_t) - local_t;
        local_t - (local(local_t - off) - (local_t - off))
    }
    /// UTC milliseconds of a local wall-clock time.
    pub fn utc_ms(local_t: f64) -> i64 {
        (unix(local_t) * 1000.0).round() as i64
    }
    pub fn now() -> f64 {
        local(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0))
    }
}

/// Periods on disk: `<out>/YYYY-MM-DD/HH-MM-SS_to_HH-MM-SS_<n>s.jpg` plus `<out>/YYYY-MM-DD/index.csv`.
#[cfg(feature = "db")]
pub mod db;

pub mod index {
    use super::clock::{fmt_day, fmt_time};
    use std::fs;
    use std::io::{self, Write};
    use std::path::{Path, PathBuf};

    pub const HEADER: &str = "start,end,seconds,kind,peak_pct,moving_frames,image,source,offset_s";

    /// One line of index.csv. `image` empty for periods without a picture (kind `light`).
    pub struct Row<'a> {
        pub start: f64,
        pub end: f64,
        pub kind: &'a str,
        pub peak_pct: f32,
        pub moving_frames: u32,
        pub image: &'a str,
        pub source: &'a str,
        pub offset_s: f64,
    }

    fn seconds(start: f64, end: f64) -> i64 {
        (end - start).round().max(1.0) as i64
    }

    /// The folder for the day a period starts in (created).
    pub fn day_dir(out: &Path, start: f64) -> io::Result<PathBuf> {
        let d = out.join(fmt_day(start));
        fs::create_dir_all(&d)?;
        Ok(d)
    }

    /// `HH-MM-SS_to_HH-MM-SS_<n>s.jpg`
    pub fn picture_name(start: f64, end: f64) -> String {
        format!("{}_to_{}_{}s.jpg", fmt_time(start, '-'), fmt_time(end, '-'), seconds(start, end))
    }

    /// Append a row to the day's index.csv, writing the header first if the file is new.
    pub fn append(out: &Path, r: &Row) -> io::Result<()> {
        let idx = day_dir(out, r.start)?.join("index.csv");
        let new = !idx.exists();
        let mut f = fs::OpenOptions::new().create(true).append(true).open(&idx)?;
        let mut line = String::new();
        if new {
            line += HEADER;
            line.push('\n');
        }
        line += &format!(
            "{} {},{} {},{},{},{:.1},{},{},{},{:.1}\n",
            fmt_day(r.start), fmt_time(r.start, ':'), fmt_day(r.end), fmt_time(r.end, ':'),
            seconds(r.start, r.end), r.kind, r.peak_pct, r.moving_frames, r.image, r.source, r.offset_s
        );
        f.write_all(line.as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::clock::*;

    #[test]
    fn names_and_round_trip() {
        let t = name_time("2026-12-03_14-08-21.mp4").unwrap();
        assert_eq!((fmt_day(t), fmt_time(t, ':')), ("2026-12-03".into(), "14:08:21".into()));
        assert_eq!(name_time("cam1/2026/12/03/14-08-21.mp4"), Some(t));
        // local wall clock -> UTC and back
        let u = 1_796_845_997.0;
        assert_eq!(unix(local(u)), u);
        assert_eq!(name_time("20261203140821.mkv"), Some(t));
        assert_eq!(parse_datetime("2026-12-03 14:08:21"), Some(t));
        assert_eq!(name_time("clip-7.mp4"), None);
        assert_eq!(name_time("2026-13-03_14-08-21.mp4"), None); // month 13
        let leap = name_time("2028-02-29_23-59-59.mp4").unwrap();
        assert_eq!(fmt_day(leap + 1.0), "2028-03-01");
    }
}
