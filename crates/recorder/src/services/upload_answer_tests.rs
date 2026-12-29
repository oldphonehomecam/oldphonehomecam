//! Wanted pieces, lost and forgotten ones, a quiet home computer, and what the home refuses.

use domain::{Kind, Piece};
use protocol::{Msg, Reason};

use crate::models::step::Step;
use crate::services::upload::Upload;
use crate::services::upload_tests::{piece, welcome};

#[test]
fn wanted_lost_forgotten_and_quiet() {
    let mut u = Upload::<Piece>::new(0.0);
    u.on_message(welcome(), 0.0);
    assert!(u.due(1.0));
    u.offer(
        vec![piece("a", Kind::Chunk, Some("p1")), piece("b", Kind::Chunk, Some("p2"))],
        1.0,
    );
    let Step::Send(want) = u.on_message(
        Msg::Want {
            hashes: vec!["a".into(), "kept".into()],
        },
        2.0,
    ) else {
        panic!("send")
    };
    assert!(want[0].1.is_some() && want[1].1.is_none(), "offered, then a kept video");
    u.lost("a");
    let Step::Forget(p) = u.on_message(
        Msg::Forget {
            camera: "c".into(),
            recording: "p2".into(),
        },
        3.0,
    ) else {
        panic!("forget")
    };
    assert_eq!(p, "p2");
    assert!(u.due(5.0), "both gone: offer again");
    u.offer(vec![piece("c", Kind::Still, None)], 5.0);
    assert!(!u.due(60.0));
    assert!(!u.due(66.0), "the quiet home computer is noticed first");
    assert!(u.due(70.0), "then offered again");
}

#[test]
fn refusals() {
    let mut u = Upload::<Piece>::new(0.0);
    let mut wait = |reason: Reason| match u.on_message(Msg::Error { reason: reason.clone() }, 0.0) {
        Step::Refused { reason: said, wait_s } if said == reason => Some(wait_s),
        Step::Removed => None,
        _ => panic!("refused"),
    };
    assert_eq!(wait(Reason::CameraWaits), Some(5), "the owner may be at it");
    assert_eq!(wait(Reason::NotAtHome), Some(20));
    assert_eq!(wait(Reason::CameraRemoved), None, "it stops");
}
