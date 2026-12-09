//! Shared by the motionbox binaries.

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
}

#[cfg(test)]
mod tests {
    use super::clock::*;

    #[test]
    fn names_and_round_trip() {
        let t = name_time("2026-12-03_14-08-21.mp4").unwrap();
        assert_eq!((fmt_day(t), fmt_time(t, ':')), ("2026-12-03".into(), "14:08:21".into()));
        assert_eq!(name_time("cam1/2026/12/03/14-08-21.mp4"), Some(t));
        assert_eq!(name_time("20261203140821.mkv"), Some(t));
        assert_eq!(parse_datetime("2026-12-03 14:08:21"), Some(t));
        assert_eq!(name_time("clip-7.mp4"), None);
        assert_eq!(name_time("2026-13-03_14-08-21.mp4"), None); // month 13
        let leap = name_time("2028-02-29_23-59-59.mp4").unwrap();
        assert_eq!(fmt_day(leap + 1.0), "2028-03-01");
    }
}
