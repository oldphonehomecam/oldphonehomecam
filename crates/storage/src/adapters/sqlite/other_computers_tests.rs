//! Pieces on their way to another computer.

use domain::Kind;
use domain::{Ms, Piece};

use crate::adapters::sqlite::store::Store;

pub(crate) fn store(name: &str) -> Store {
    let d = std::env::temp_dir().join(format!("store-computers-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    Store::open(&d).unwrap()
}

pub(super) fn put(s: &mut Store, kind: Kind, t0: Ms, bytes: &[u8]) -> String {
    let p = Piece::new("home", "camera", kind, t0, t0 + 1, None, 0, bytes);
    s.put(&p, bytes).unwrap();
    p.hash
}

#[test]
fn a_new_computer_gets_everything_newest_first_and_then_what_comes() {
    let mut s = store("queue");
    let old = put(&mut s, Kind::Chunk, 1000, b"old");
    let new = put(&mut s, Kind::Chunk, 9000, b"new");
    let pic = put(&mut s, Kind::Picture, 500, b"pic");
    s.track().unwrap();
    let first = put(&mut s, Kind::Chunk, 9500, b"alone");
    assert_eq!(s.computer_lacks("k-b").unwrap(), 0, "no other computer");
    s.add_computer("k-b").unwrap();
    s.track().unwrap();
    s.add_computer("k-b").unwrap();
    s.mark_forwarded(std::slice::from_ref(&new)).unwrap();
    let next = |s: &Store| {
        s.for_computer("k-b", 10)
            .unwrap()
            .into_iter()
            .map(|(p, f)| (p.hash, f))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        next(&s),
        [
            (pic.clone(), false),
            (first.clone(), false),
            (new.clone(), true),
            (old.clone(), false)
        ]
    );
    s.computer_has("k-b", &[pic, first]).unwrap();
    let live = put(&mut s, Kind::Chunk, 9900, b"live");
    assert_eq!(
        next(&s).iter().map(|x| &x.0).collect::<Vec<_>>(),
        [&live, &new, &old],
        "what comes now goes before the old"
    );
    s.delete_video("home", "camera", 5000, false, false).unwrap();
    assert_eq!(s.computer_lacks("k-b").unwrap(), 2, "one deleted here isn't sent");
    s.remove_computer("k-b").unwrap();
    put(&mut s, Kind::Chunk, 9950, b"after");
    assert_eq!(s.computer_lacks("k-b").unwrap(), 0);
}
