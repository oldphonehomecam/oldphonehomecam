//! Which parts are looked at, and what in them moved.

use crate::services::parts::moved;
use crate::*;

#[test]
fn parts_hold_what_moved_with_room_around() {
    // two boxes of one cat, and a speck far away
    let boxes = [
        [0.40, 0.40, 0.45, 0.50],
        [0.46, 0.42, 0.52, 0.55],
        [0.90, 0.05, 0.92, 0.08],
    ];
    let p = parts(&boxes, 1280.0, 720.0);
    assert_eq!(p.len(), 2);
    for (part, b) in [(p[0], boxes[0]), (p[0], boxes[1]), (p[1], boxes[2])] {
        assert!(
            part[0] <= b[0] * 1280.0 && part[1] <= b[1] * 720.0 && part[2] >= b[2] * 1280.0 && part[3] >= b[3] * 720.0,
            "{part:?} {b:?}"
        );
        assert!(
            (part[2] - part[0] - 256.0).abs() < 0.1 && (part[3] - part[1] - 256.0).abs() < 0.1,
            "{part:?}"
        );
    }
    assert_eq!(parts(&[], 1280.0, 720.0), Vec::<Area>::new());
}

#[test]
fn parts_stay_in_the_picture() {
    for (w, h) in [(1280.0, 720.0), (360.0, 640.0), (200.0, 100.0)] {
        for b in [
            [0.0, 0.0, 1.0, 1.0],
            [0.0, 0.0, 0.01, 0.01],
            [0.98, 0.97, 1.0, 1.0],
            [0.0, 0.4, 1.0, 0.5],
        ] {
            let p = parts(&[b], w, h)[0];
            assert!(
                p[0] >= 0.0 && p[1] >= 0.0 && p[2] <= w + 0.01 && p[3] <= h + 0.01 && p[2] > p[0] && p[3] > p[1],
                "{p:?} of {w}x{h}"
            );
        }
    }
}

#[test]
fn only_what_moved_counts() {
    let curtain = [[0.8, 0.1, 0.9, 0.6]];
    assert!(!moved(&[0.1, 0.5, 0.5, 0.9], &curtain), "someone on the sofa");
    assert!(moved(&[0.75, 0.0, 0.95, 0.9], &curtain));
    // only its legs moved
    assert!(moved(&[0.1, 0.1, 0.3, 0.9], &[[0.12, 0.7, 0.25, 0.9]]));
    assert!(!moved(&[0.0, 0.0, 0.801, 0.5], &curtain), "they only touch");
}
