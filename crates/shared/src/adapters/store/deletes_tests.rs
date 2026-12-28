//! A delete counts once, and keeps late pieces out.

use std::sync::Mutex;

use domain::{Kind, Piece};
use storage::Store;

use crate::adapters::store::deletes::{drop_deleted, recent_deletes};

#[test]
fn a_delete_drops_once_and_turns_late_pieces_away() {
    let d = std::env::temp_dir().join(format!("homecamd-marks-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    let mut st = Store::open(&d).unwrap();
    let chunk = |n: u8| {
        Piece::new(
            "h",
            "camera",
            Kind::Chunk,
            1000 + i64::from(n),
            2000,
            Some("p1"),
            u32::from(n),
            &[n],
        )
    };
    st.put(&chunk(0), &[0]).unwrap();
    assert!(
        drop_deleted(&mut st, "h", "camera", "p1").unwrap(),
        "first time: dropped, pass it on"
    );
    assert!(
        !drop_deleted(&mut st, "h", "camera", "p1").unwrap(),
        "coming back around: nothing to pass on"
    );
    assert_eq!(
        st.pieces("h", "camera", Kind::Chunk, 0, i64::MAX).unwrap(),
        [] as [Piece; 0]
    );
    assert_eq!(recent_deletes(&mut st, "h"), vec![("camera".into(), "p1".into())]);
    assert_eq!(recent_deletes(&mut st, "other"), [] as [(String, String); 0]);

    // a piece of it the camera still had: acknowledged so it lets go, but not stored
    let store = Mutex::new(st);
    let (want, ack) =
        crate::actions::receive_pieces::Inbox::default().have(&store, vec![chunk(1)], |_| true, |_| false);
    assert_eq!(want, [] as [String; 0]);
    assert_eq!(ack, vec![chunk(1).hash]);
}
