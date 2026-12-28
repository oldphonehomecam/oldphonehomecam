//! Long recordings are cut.

use crate::models::frame::Frame;
use crate::models::params::Params;
use crate::models::recording::Closed;
use crate::services::grouper::Grouper;

#[test]
fn long_recordings_are_split() {
    let mut g = Grouper::new(&Params {
        max_secs: 60.0,
        ..Params::default()
    });
    let moving = || Frame {
        active: true,
        moving: true,
        blocks: 5,
        frac: 0.1,
        ..Frame::default()
    };
    let mut closed = 0;
    for i in 0..300 {
        if let Some(Closed::Motion(p)) = g.push(f64::from(i) * 0.5, moving(), || i) {
            assert!(p.end - p.start < 60.0);
            closed += 1;
        }
    }
    assert_eq!(closed, 2);
    assert!(g.is_open());
}
