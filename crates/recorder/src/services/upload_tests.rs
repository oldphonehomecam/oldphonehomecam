//! Offers, acks, and what the home refuses.

use std::collections::HashMap;

use domain::Kind;
use domain::{CameraRetention, Piece};
use protocol::Msg;

use crate::models::step::Step;
use crate::services::upload::Upload;

pub(crate) fn piece(hash: &str, kind: Kind, recording: Option<&str>) -> Piece {
    Piece {
        hash: hash.into(),
        home_id: "home".into(),
        camera: "c".into(),
        kind,
        t0: 0,
        t1: 0,
        recording: recording.map(Into::into),
        seq: 0,
        size: 1,
        held: false,
    }
}

fn welcome() -> Msg {
    Msg::Welcome {
        home_id: "home".into(),
        home_name: "Home".into(),
        tz: String::new(),
        owner: false,
        settings: None,
        codecs: vec![],
        hour12: false,
    }
}

#[test]
fn offers_after_welcome_then_waits_for_the_ack() {
    let mut u = Upload::<Piece>::new(0.0);
    assert!(!u.due(0.0), "nothing before the welcome");
    u.on_message(welcome(), 0.0);
    assert!(u.due(1.0));
    let ready: Vec<Piece> = (0..50).map(|i| piece(&format!("h{i}"), Kind::Still, None)).collect();
    let Some(Msg::Have { pieces }) = u.offer(ready, 1.0) else {
        panic!("an offer")
    };
    assert_eq!(pieces.len(), 40);
    assert!(!u.due(5.0), "not while pieces are in flight");
    let Step::Done { pieces, prune } = u.on_message(
        Msg::Ack {
            hashes: pieces.iter().map(|p| p.hash.clone()).collect(),
        },
        6.0,
    ) else {
        panic!("done")
    };
    assert_eq!(pieces.len(), 40);
    assert!(pieces.iter().all(|(_, keep)| !keep) && prune.is_none());
    assert!(u.due(6.5), "all acknowledged: the next offer");
    assert!(u.offer(vec![], 6.5).is_none(), "nothing left");
    assert!(!u.due(7.0), "the outbox is looked at every 2 s");
    assert!(u.due(8.6));
}

#[test]
fn keeps_video_when_the_home_holds_videos_on_the_camera() {
    let mut u = Upload::<Piece>::new(0.0);
    u.on_message(welcome(), 0.0);
    u.on_message(
        Msg::CameraRetention {
            retention: Some(CameraRetention { gb: 2, days: 7 }),
        },
        0.0,
    );
    assert!(u.due(1.0));
    u.offer(
        vec![piece("v", Kind::Chunk, Some("p1")), piece("s", Kind::Still, None)],
        1.0,
    );
    let Step::Done { pieces, prune } = u.on_message(
        Msg::Ack {
            hashes: vec!["v".into(), "s".into()],
        },
        2.0,
    ) else {
        panic!("done")
    };
    let keep: HashMap<String, bool> = pieces.into_iter().map(|(p, k)| (p.hash, k)).collect();
    assert_eq!((keep["v"], keep["s"]), (true, false));
    assert!(prune.is_some());
}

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
    let Step::Refused { approving, wait_s, .. } = u.on_message(
        Msg::Error {
            message: "waiting for the owner to approve this camera".into(),
        },
        0.0,
    ) else {
        panic!()
    };
    assert!(approving && wait_s == 5);
    let Step::Refused {
        approving,
        wait_s,
        status,
    } = u.on_message(
        Msg::Error {
            message: "cameras must be on the home network".into(),
        },
        0.0,
    )
    else {
        panic!()
    };
    assert!(!approving && wait_s == 20 && status.contains("home network"));
    assert!(matches!(
        u.on_message(
            Msg::Error {
                message: "the owner removed this camera".into()
            },
            0.0
        ),
        Step::Removed
    ));
}
