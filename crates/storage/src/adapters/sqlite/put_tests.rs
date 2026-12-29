//! What a new piece does to what is there.

use domain::{Kind, Ms, Piece, Recording};

use crate::adapters::sqlite::test_store::{recording, tmp};
use crate::Store;

#[test]
fn a_record_is_filed_under_the_home_its_piece_was_let_into() {
    let s = Store::open(&tmp("record-home")).unwrap();
    let rec = serde_json::to_vec(&recording("p1000", 1000, 6000, 0, None)).unwrap();
    // the record inside says home/kitchen
    let piece = Piece::new("beach", "porch", Kind::Recording, 1000, 6000, Some("p1000"), 0, &rec);
    s.pieces().put(&piece, &rec).unwrap();
    assert_eq!(
        s.recordings().list("home", "kitchen", 0, Ms::MAX).unwrap(),
        [] as [Recording; 0],
        "not into another home"
    );
    let [p] = &s.recordings().list("beach", "porch", 0, Ms::MAX).unwrap()[..] else {
        panic!("one record")
    };
    assert_eq!(
        (p.home_id.as_str(), p.camera.as_str(), p.start),
        ("beach", "porch", 1000)
    );
}

#[test]
fn a_held_piece_is_listed_without_bytes() {
    let root = tmp("held");
    let s = Store::open(&root).unwrap();
    let pieces = s.pieces();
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
    assert!(pieces.put_held(&p).unwrap());
    assert!(!pieces.put_held(&p).unwrap());
    let picture = Piece {
        kind: Kind::Picture,
        ..p.clone()
    };
    assert!(pieces.put_held(&picture).is_err(), "only video stays on a camera");
    assert!(pieces.get(&p.hash).unwrap().unwrap().held);
    assert_eq!(
        pieces.oldest_video("home").unwrap(),
        None,
        "a held entry is not video this store holds"
    );
    assert_eq!(pieces.read(&p.hash).unwrap(), None);
    assert_eq!(s.recordings().video("home", "camera", "p1").unwrap().len(), 1);
    let freed = pieces.delete_video("home", "camera", i64::MAX, false, false).unwrap();
    assert_eq!(freed, 0);
    assert!(pieces.has(&p.hash).unwrap(), "stored-video deletes leave held entries");
    s.recordings().delete("home", "camera", "p1").unwrap();
    assert!(!pieces.has(&p.hash).unwrap());
}

#[test]
fn an_external_piece_can_be_a_picture_or_still() {
    let s = Store::open(&tmp("external")).unwrap();
    let pieces = s.pieces();
    let pic = Piece::new("home", "camera", Kind::Picture, 1000, 1000, Some("p1"), 0, b"pic");
    let still = Piece::new("home", "camera", Kind::Still, 2000, 2000, None, 0, b"still");
    let rec = Piece::new("home", "camera", Kind::Recording, 1000, 2000, Some("p1"), 0, b"{}");
    let recap = Piece::new("home", "camera", Kind::Recap, 0, 86_400_000, None, 0, b"recap");
    assert!(pieces.put_external(&pic).unwrap());
    assert!(!pieces.put_external(&pic).unwrap());
    assert!(pieces.put_external(&still).unwrap());
    assert!(pieces.put_external(&rec).is_err(), "records stay on disk");
    assert!(pieces.put_external(&recap).is_err(), "recap pictures stay on disk");
    assert_eq!(pieces.read(&pic.hash).unwrap(), None);
    assert_eq!(
        pieces.span("home", Some("camera"), Kind::Still).unwrap(),
        (Some(2000), Some(2000))
    );
    s.recordings().delete("home", "camera", "p1").unwrap();
    assert!(!pieces.has(&pic.hash).unwrap());
    assert!(pieces.has(&still.hash).unwrap());
}
