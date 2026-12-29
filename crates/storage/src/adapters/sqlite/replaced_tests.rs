//! Pieces that come too late, and those a newer one replaces.

use std::fs;

use domain::{Kind, Ms, Piece, Recording};

use crate::adapters::sqlite::test_store::{recording, tmp};
use crate::Store;

#[test]
fn a_rebuilt_recap_replaces_the_older() {
    let root = tmp("recap");
    let s = Store::open(&root).unwrap();
    let pieces = s.pieces();
    let day = 1_796_871_600_000;
    let recap = |seq: u32, b: &[u8]| Piece::new("home", "kitchen", Kind::Recap, day, day + 86_400_000, None, seq, b);
    let (a, b) = (recap(1, b"first"), recap(2, b"second"));
    assert!(pieces.put(&a, b"first").unwrap());
    assert!(pieces.put(&b, b"second").unwrap());
    assert!(
        !pieces.put(&recap(1, b"late copy"), b"late copy").unwrap(),
        "an older build arriving late is ignored"
    );
    let left = pieces.list("home", "kitchen", Kind::Recap, day, day + 1).unwrap();
    assert_eq!(left.iter().map(|p| p.seq).collect::<Vec<_>>(), vec![2]);
    let freed = pieces
        .delete_recaps("home", "kitchen", Kind::Recap, day, day + 1)
        .unwrap();
    assert_eq!(freed, 6);
    assert_eq!(pieces.span("home", None, Kind::Recap).unwrap(), (None, None));
    for (i, t) in [day + 5, day + 1, day + 9].into_iter().enumerate() {
        let b = [i as u8];
        let camera = if i == 2 { "hall" } else { "kitchen" };
        pieces
            .put(&Piece::new("home", camera, Kind::Still, t, t, None, 0, &b), &b)
            .unwrap();
    }
    assert_eq!(
        pieces.span("home", Some("kitchen"), Kind::Still).unwrap(),
        (Some(day + 1), Some(day + 5))
    );
    assert_eq!(
        pieces.span("home", None, Kind::Still).unwrap(),
        (Some(day + 1), Some(day + 9))
    );
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn video_end_drops_chunks_sent_too_soon() {
    let root = tmp("video");
    let s = Store::open(&root).unwrap();
    let pieces = s.pieces();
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
    let put_rec = |rec: &Recording| {
        let b = serde_json::to_vec(rec).unwrap();
        let piece = Piece::new(
            "home",
            "kitchen",
            Kind::Recording,
            rec.start,
            rec.end,
            Some(&rec.id),
            rec.rev,
            &b,
        );
        pieces.put(&piece, &b).unwrap();
    };
    put_rec(&rec);
    for i in 0..4 {
        let (p, c) = chunk(i);
        pieces.put(&p, &c).unwrap();
    }
    // closed: the video ends 3 s in; chunks starting after that go, and late ones are refused
    (rec.open, rec.rev, rec.end, rec.video_end) = (false, 1, t + 1000, Some(t + 3000));
    put_rec(&rec);
    let (late, c) = chunk(5);
    assert!(!pieces.put(&late, &c).unwrap());
    let video = s.recordings().video("home", "kitchen", &id).unwrap();
    assert_eq!(video.iter().map(|p| p.seq).collect::<Vec<_>>(), vec![1, 2]);
    fs::remove_dir_all(&root).unwrap();
}
