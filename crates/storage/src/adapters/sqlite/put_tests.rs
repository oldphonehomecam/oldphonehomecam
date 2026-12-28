//! What a new piece does to what is there.

use std::fs;

use domain::{Kind, Ms, Piece, Recording};

use crate::adapters::sqlite::store_tests::{recording, tmp};
use crate::Store;

#[test]
fn a_record_is_filed_under_the_home_its_piece_was_let_into() {
    let mut s = Store::open(&tmp("record-home")).unwrap();
    let rec = serde_json::to_vec(&recording("p1000", 1000, 6000, 0, None)).unwrap();
    // the record inside says home/kitchen
    s.put(
        &Piece::new("beach", "porch", Kind::Recording, 1000, 6000, Some("p1000"), 0, &rec),
        &rec,
    )
    .unwrap();
    assert_eq!(
        s.recordings("home", "kitchen", 0, Ms::MAX).unwrap(),
        [] as [Recording; 0],
        "not into another home"
    );
    let [p] = &s.recordings("beach", "porch", 0, Ms::MAX).unwrap()[..] else {
        panic!("one record")
    };
    assert_eq!(
        (p.home_id.as_str(), p.camera.as_str(), p.start),
        ("beach", "porch", 1000)
    );
}

#[test]
fn a_rebuilt_recap_replaces_the_older() {
    let root = tmp("recap");
    let mut s = Store::open(&root).unwrap();
    let day = 1_796_871_600_000;
    let recap = |seq: u32, b: &[u8]| Piece::new("home", "kitchen", Kind::Recap, day, day + 86_400_000, None, seq, b);
    let (a, b) = (recap(1, b"first"), recap(2, b"second"));
    assert!(s.put(&a, b"first").unwrap());
    assert!(s.put(&b, b"second").unwrap());
    assert!(
        !s.put(&recap(1, b"late copy"), b"late copy").unwrap(),
        "an older build arriving late is ignored"
    );
    let left = s.pieces("home", "kitchen", Kind::Recap, day, day + 1).unwrap();
    assert_eq!(left.iter().map(|p| p.seq).collect::<Vec<_>>(), vec![2]);
    assert_eq!(
        s.delete_recaps("home", "kitchen", Kind::Recap, day, day + 1).unwrap(),
        6
    );
    assert_eq!(s.span("home", None, Kind::Recap).unwrap(), (None, None));
    for (i, t) in [day + 5, day + 1, day + 9].into_iter().enumerate() {
        let b = [i as u8];
        s.put(
            &Piece::new(
                "home",
                if i == 2 { "hall" } else { "kitchen" },
                Kind::Still,
                t,
                t,
                None,
                0,
                &b,
            ),
            &b,
        )
        .unwrap();
    }
    assert_eq!(
        s.span("home", Some("kitchen"), Kind::Still).unwrap(),
        (Some(day + 1), Some(day + 5))
    );
    assert_eq!(
        s.span("home", None, Kind::Still).unwrap(),
        (Some(day + 1), Some(day + 9))
    );
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn video_end_drops_chunks_sent_too_soon() {
    let root = tmp("video");
    let mut s = Store::open(&root).unwrap();
    let t = 1_796_845_997_000;
    let id = Recording::id_for(t);
    let chunk = |i: u32| {
        let c = vec![7, i as u8];
        (
            Piece::new(
                "home",
                "kitchen",
                Kind::Chunk,
                t + Ms::from(i) * 2000,
                t + Ms::from(i + 1) * 2000,
                Some(&id),
                i + 1,
                &c,
            ),
            c,
        )
    };
    // an open record and 4 chunks, as a camera sends them while the recording lasts
    let mut rec = recording(&id, t, t, 0, None);
    rec.open = true;
    let put_rec = |s: &mut Store, rec: &Recording| {
        let b = serde_json::to_vec(rec).unwrap();
        s.put(
            &Piece::new(
                "home",
                "kitchen",
                Kind::Recording,
                rec.start,
                rec.end,
                Some(&rec.id),
                rec.rev,
                &b,
            ),
            &b,
        )
        .unwrap();
    };
    put_rec(&mut s, &rec);
    for i in 0..4 {
        let (p, c) = chunk(i);
        s.put(&p, &c).unwrap();
    }
    // closed: the video ends 3 s in; chunks starting after that go, and late ones are refused
    (rec.open, rec.rev, rec.end, rec.video_end) = (false, 1, t + 1000, Some(t + 3000));
    put_rec(&mut s, &rec);
    let (late, c) = chunk(5);
    assert!(!s.put(&late, &c).unwrap());
    let video = s.recording_video("home", "kitchen", &id).unwrap();
    assert_eq!(video.iter().map(|p| p.seq).collect::<Vec<_>>(), vec![1, 2]);
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_held_piece_is_listed_without_bytes() {
    let root = tmp("held");
    let mut s = Store::open(&root).unwrap();
    let p = Piece {
        held: true,
        ..Piece::new(
            "home",
            "camera",
            Kind::Chunk,
            1000,
            3000,
            Some("p1"),
            1,
            b"on the camera",
        )
    };
    assert!(s.put_held(&p).unwrap());
    assert!(!s.put_held(&p).unwrap());
    assert!(
        s.put_held(&Piece {
            kind: Kind::Picture,
            ..p.clone()
        })
        .is_err(),
        "only video stays on a camera"
    );
    assert!(s.piece(&p.hash).unwrap().unwrap().held);
    assert_eq!(
        s.oldest_stored_video("home").unwrap(),
        None,
        "a held entry is not video this store holds"
    );
    assert_eq!(s.read(&p.hash).unwrap(), None);
    assert_eq!(s.recording_video("home", "camera", "p1").unwrap().len(), 1);
    assert_eq!(s.delete_video("home", "camera", i64::MAX, false, false).unwrap(), 0);
    assert!(s.has(&p.hash).unwrap(), "stored-video deletes leave held entries");
    s.delete_recording("home", "camera", "p1").unwrap();
    assert!(!s.has(&p.hash).unwrap());
}
