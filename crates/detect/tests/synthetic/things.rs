//! Things that move are found, whatever the light does; what only flickers is not.

use crate::scene::Thing;
use crate::watch::{run, steady};

/// A 24x16 cat walking left to right across the floor between frames 80 and 140.
fn walker() -> Thing {
    Thing {
        at: Box::new(|i| (80..140).contains(&i).then(|| (10 + (i - 80) * 5, 130))),
        w: 24,
        h: 16,
    }
}

const fn overlaps_path(b: &[usize; 4]) -> bool {
    // path covers y 130..146 -> blocks 16..18
    b[1] <= 18 && b[3] >= 16
}

#[test]
fn walker_is_one_recording_boxed_on_its_path() {
    let s = run(300, &steady, &[walker()], 2.0, 1.0);
    assert_eq!(s.motion.len(), 1, "{:?}", s.motion);
    let (start, end, boxes) = &s.motion[0];
    assert!(
        (39.0..=42.0).contains(start) && (68.0..=80.0).contains(end),
        "recording {start}..{end}"
    );
    assert!(boxes.iter().any(overlaps_path), "boxes {boxes:?}");
}

#[test]
fn walker_found_while_the_lamp_switches() {
    let s = run(300, &|i, _, _| if i >= 110 { 1.8 } else { 1.0 }, &[walker()], 2.0, 1.0);
    assert!(!s.motion.is_empty(), "walker lost under a light step");
    assert!(
        s.motion.iter().all(|(st, _, _)| (39.0..=56.0).contains(st)),
        "{:?}",
        s.motion
    );
}

#[test]
fn walker_found_at_night() {
    // room at 15% brightness with stronger sensor noise; the cat is light fur
    let s = run(300, &steady, &[walker()], 5.0, 0.15);
    assert_eq!(s.motion.len(), 1, "{:?}", s.motion);
}

#[test]
fn object_left_behind_is_absorbed() {
    // walks in for 10 s, then stays put for the rest of the video
    let bag = Thing {
        at: Box::new(|i| (i >= 80).then(|| (10 + (i.min(100) - 80) * 5, 130))),
        w: 24,
        h: 16,
    };
    let s = run(400, &steady, &[bag], 2.0, 1.0);
    assert_eq!(s.motion.len(), 1, "{:?}", s.motion);
    let (_, end, _) = s.motion[0];
    assert!(
        end < 50.0 + 10.0 + 10.0,
        "still object kept the recording open until {end}"
    );
}

#[test]
fn burned_in_clock_is_muted() {
    // a pattern on two adjacent blocks that appears and vanishes every frame, like clock digits
    let clock = Thing {
        at: Box::new(|i| (i % 2 == 1).then_some((8, 8))),
        w: 16,
        h: 8,
    };
    let s = run(300, &steady, &[clock], 2.0, 1.0);
    assert!(s.motion.is_empty(), "{:?}", s.motion);
}

#[test]
fn scattered_twitches_are_not_motion() {
    // a small thing that flips between two looks every 8 s (a curtain edge, a reflection):
    // each flip is one frame of movement, never a burst
    let flip = Thing {
        at: Box::new(|i| (i / 16 % 2 == 1).then_some((200, 140))),
        w: 16,
        h: 16,
    };
    let s = run(400, &steady, &[flip], 2.0, 1.0);
    assert!(s.motion.is_empty(), "{:?}", s.motion);
}
