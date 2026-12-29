//! What a finished recording holds.

use domain::{Between, CameraSettings, Kind, Recording};
use media::{Codec, Track};

use crate::services::recording::look_tests::{frame, Mem};
use crate::services::recording::state::Rec;

/// A camera that keeps nothing between recordings.
fn camera() -> Rec<Mem> {
    let settings = CameraSettings {
        between: Between::Nothing,
        ..Default::default()
    };
    Rec::new("home", "k-1", settings, Mem::default())
}

/// An H.264 track of `width` x `height`.
fn track(width: u16, height: u16) -> Track {
    Track {
        codec: Codec::Avc {
            avcc: vec![1, 0x64, 0, 0x1f, 0xff, 0xe1, 0, 0, 1, 0, 0],
        },
        width,
        height,
    }
}

/// The camera sees the moving test picture at `t_us`, and gives each picture it is asked for.
fn see(r: &mut Rec<Mem>, t_us: i64) {
    for want in r.gray(t_us, &frame(t_us as f64 / 1e6), detect::W, detect::H, detect::W) {
        r.jpeg(want.id, b"jpeg".to_vec());
    }
}

/// The recording records it wrote, in order.
fn records(r: &Rec<Mem>) -> Vec<Recording> {
    r.out
        .pieces
        .iter()
        .filter(|(p, _)| p.kind == Kind::Recording)
        .map(|(_, b)| serde_json::from_slice(b).unwrap())
        .collect()
}

#[test]
fn a_crossing_makes_one_recording_with_video_and_a_picture() {
    let mut r = camera();
    r.set_track(track(640, 360));
    let fps = 10;
    for n in 0..(60 * fps) {
        let t_us = i64::from(n) * 1_000_000 / i64::from(fps);
        see(&mut r, t_us);
        r.sample(t_us, vec![0, 0, 0, 1, 0x65], n % (2 * fps) == 0);
    }
    let kinds = |k: Kind| r.out.pieces.iter().filter(|(p, _)| p.kind == k).count();
    let records = records(&r);
    let last = records.last().expect("a recording record");
    assert_eq!(records.len(), 2, "an open record, then the closed one");
    assert!(!last.open && last.kind == "motion" && last.picture.is_some());
    assert_eq!(kinds(Kind::Init), 1);
    assert_eq!(kinds(Kind::Picture), 1);
    // pre-roll (10 s) + 8 s of movement + post-roll (5 s), in 2 s chunks, give or take one
    let chunks = kinds(Kind::Chunk);
    assert!((10..=14).contains(&chunks), "{chunks} chunks");
    assert!(r.out.open.is_none());
    assert_eq!(r.recordings, 1);
}

#[test]
fn a_video_keeps_the_shape_it_opened_with() {
    let mut r = camera();
    r.set_track(track(640, 360));
    for n in 0..(60 * 2) {
        let t_us = i64::from(n) * 500_000;
        if n == 50 {
            // a new encoder in the middle of the movement (20 s to 28 s)
            r.set_track(track(360, 640));
        }
        see(&mut r, t_us);
    }
    let last = records(&r).pop().unwrap();
    assert!(!last.open && (last.width, last.height) == (640, 360), "{last:?}");
}

#[test]
fn stopping_mid_movement_finishes_the_recording_as_movement() {
    let mut r = camera();
    for n in 0..(25 * 2) {
        see(&mut r, i64::from(n) * 500_000);
    }
    assert!(r.is_recording());
    r.stop();
    let last = records(&r).pop().unwrap();
    assert!(!last.open && last.kind == "motion" && last.end > last.start, "{last:?}");
    assert!(r.out.open.is_none() && !r.is_recording());
}
