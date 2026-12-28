//! Which of a day's videos show.

use crate::models::day_list::Vid;
use crate::services::day_groups::{NEWEST, PICKS, WHOLE, groups};
use domain::{Ms, Recording};
use std::collections::HashMap;

pub(crate) fn vid(camera: &str, start: Ms, hour: usize, peak: f32) -> Vid {
    let p = Recording {
        id: format!("p{start}"),
        home_id: "s".into(),
        camera: camera.into(),
        start,
        end: start + 5000,
        open: false,
        rev: 1,
        kind: "motion".into(),
        peak_pct: peak,
        moving_frames: 10,
        boxes: vec![],
        picture: None,
        codec: None,
        width: 1280,
        height: 720,
        video_end: None,
        recognition: None,
    };
    Vid {
        p,
        hour,
        time: String::new(),
    }
}

/// Newest first: `n` videos in each hour, one a minute, from two cameras.
pub(crate) fn day(hours: &[(usize, usize)]) -> Vec<Vid> {
    let mut v: Vec<Vid> = hours
        .iter()
        .flat_map(|&(h, n)| {
            (0..n).map(move |i| {
                vid(
                    if i % 2 == 0 { "a" } else { "b" },
                    (h * 60 + i) as Ms * 60_000,
                    h,
                    i as f32,
                )
            })
        })
        .collect();
    v.sort_by_key(|v| std::cmp::Reverse(v.p.start));
    v
}

#[test]
fn a_day_with_few_shows_them_all() {
    let g = groups(&day(&[(9, 6), (3, 6)]), &HashMap::new(), NEWEST);
    assert_eq!((g.len(), g[0].hour, g[0].shown.len(), g[0].more), (1, None, 12, 0));
    assert!(groups(&[], &HashMap::new(), NEWEST).is_empty());
}

#[test]
fn an_hour_shows_its_best_and_the_newest_are_always_there() {
    let v = day(&[(13, 2), (12, 20), (9, 5)]);
    let g = groups(&v, &HashMap::new(), NEWEST);
    assert_eq!(
        g.iter().map(|g| (g.hour, g.shown.len(), g.more)).collect::<Vec<_>>(),
        [(Some(13), 2, 0), (Some(12), 4, 16), (Some(9), 3, 2)]
    );
    // the newest six of the day: the two of 13:00 and four of 12:00
    assert_eq!(g[1].shown, v[2..6]);
    // in order of time, both cameras
    assert!(g[2].shown.windows(2).all(|w| w[0].p.start > w[1].p.start));
    assert!(["a", "b"].iter().all(|c| g[2].shown.iter().any(|v| v.p.camera == *c)));
    // a finished day picks everywhere
    assert_eq!(groups(&v, &HashMap::new(), 0)[1].shown.len(), PICKS);
    // an hour opened is whole
    assert_eq!(groups(&v, &HashMap::from([(12, WHOLE)]), NEWEST)[1].shown.len(), 20);
}
