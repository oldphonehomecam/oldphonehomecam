use crate::*;

#[test]
fn times_on_both_clocks() {
    let both = |h, m| (time_words(h, m, false), time_words(h, m, true).replace('\u{a0}', " "));
    let is = |a: &str, b: &str| (a.to_string(), b.to_string());
    assert_eq!(both(0, 5), is("00:05", "12:05 AM"));
    assert_eq!(both(9, 0), is("09:00", "9:00 AM"));
    assert_eq!(both(12, 0), is("12:00", "12:00 PM"));
    assert_eq!(both(23, 59), is("23:59", "11:59 PM"));
    assert_eq!(
        (hour_words(0, true), hour_words(18, true), hour_words(6, false)),
        ("12\u{a0}AM".into(), "6\u{a0}PM".into(), "06:00".into())
    );
}

#[test]
fn utc_matches_days_from_civil() {
    for t in [0i64, 951_782_400_000, 1_796_845_997_250, 4_102_444_800_000] {
        let (y, m, d, h, mi, s, ms) = utc(t);
        assert_eq!(
            (days_from_civil(y, m, d) * 86400 + h * 3600 + mi * 60 + s) * 1000 + ms,
            t
        );
    }
}
