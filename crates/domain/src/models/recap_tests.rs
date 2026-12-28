use crate::*;

#[test]
fn day_recap_sums() {
    let camera = |name: &str, videos: u32, hours: Vec<Ms>, gaps: Vec<[Ms; 2]>| CameraRecap {
        camera: name.into(),
        name: name.into(),
        videos,
        moving_ms: hours.iter().sum(),
        hours,
        gaps,
    };
    let mut hours = vec![0; 24];
    hours[18] = 60_000;
    hours[9] = 30_000;
    let mut other = vec![0; 24];
    other[9] = 40_000;
    let r = DayRecap {
        cameras: vec![camera("kitchen", 3, hours, vec![]), camera("door", 1, other, vec![])],
        ..DayRecap::default()
    };
    assert_eq!((r.videos(), r.busiest_hour(), r.quiet()), (4, Some(9), false));
    assert_eq!(r.most_active().map(|c| c.name.as_str()), Some("kitchen"));
    let q = DayRecap {
        cameras: vec![camera("kitchen", 0, vec![0; 24], vec![])],
        ..DayRecap::default()
    };
    assert_eq!((q.quiet(), q.busiest_hour(), q.most_active()), (true, None, None));
    let gap = DayRecap {
        cameras: vec![camera("kitchen", 0, vec![0; 24], vec![[0, 3_600_000]])],
        ..DayRecap::default()
    };
    assert!(!gap.quiet() && !gap.complete());
}
