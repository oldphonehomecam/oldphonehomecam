//! The best ones, spread over the day.

use domain::{Ms, Recording};

use crate::services::recaps::pick::{pick, spread};

#[test]
fn picks_spread_over_the_day() {
    let p = |start: Ms, pct: f32| Recording {
        id: format!("p{start}"),
        home_id: "h".into(),
        camera: "c".into(),
        start,
        end: start + 10_000,
        open: false,
        rev: 1,
        kind: "motion".into(),
        peak_pct: pct,
        moving_frames: 10,
        boxes: vec![],
        picture: None,
        codec: None,
        width: 0,
        height: 0,
        video_end: None,
        recognition: None,
    };
    // three strong recordings within a minute, one weaker hours away: the far one makes the cut
    let v = vec![p(0, 10.0), p(20_000, 9.9), p(40_000, 9.8), p(4 * 3_600_000, 5.0)];
    let got: Vec<Ms> = pick(&v, 2).iter().map(|p| p.start).collect();
    assert_eq!(got, vec![0, 4 * 3_600_000]);
    assert_eq!(spread(&[1, 2, 3, 4, 5, 6, 7], 3), vec![1, 4, 7]);
}
