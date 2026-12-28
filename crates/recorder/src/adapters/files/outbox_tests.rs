//! Pieces wait, are kept, and go.

use std::fs;

use domain::{Kind, Piece};

use crate::adapters::files::outbox::Outbox;

#[test]
fn pieces_go_in_and_out() {
    let dir = std::env::temp_dir().join(format!("recorder-outbox-{}", std::process::id()));
    let o = Outbox::open(dir.clone(), "home", "k-1").unwrap();
    let a = Piece::new("home", "k-1", Kind::Still, 10, 10, None, 0, b"abc");
    let b = Piece::new("home", "k-1", Kind::Chunk, 5, 7, Some("p1"), 1, b"defg");
    o.put(&a, b"abc").unwrap();
    o.put(&b, b"defg").unwrap();
    let (list, total) = o.ready();
    assert_eq!(
        list.iter().map(|p| p.hash.clone()).collect::<Vec<_>>(),
        vec![b.hash.clone(), a.hash]
    );
    assert_eq!(total, 7);
    assert_eq!(o.read(&list[0]).unwrap(), b"defg");
    o.remove(&b);
    assert_eq!(o.ready().0.len(), 1);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn sent_videos_are_kept_until_a_limit_or_a_delete() {
    let dir = std::env::temp_dir().join(format!("recorder-kept-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let o = Outbox::open(dir.clone(), "home", "k-1").unwrap();
    let day = 86_400_000;
    let now = 100 * day;
    let old = Piece::new(
        "home",
        "k-1",
        Kind::Chunk,
        now - 10 * day,
        now - 10 * day + 2000,
        Some("p1"),
        1,
        b"old",
    );
    let new = Piece::new("home", "k-1", Kind::Chunk, now - 1000, now, Some("p2"), 1, b"new");
    for p in [&old, &new] {
        o.put(p, p.hash.as_bytes()).unwrap();
        o.keep(p);
    }
    assert!(o.ready().0.is_empty(), "kept videos are not offered again");
    assert_eq!(o.kept(&new.hash).unwrap(), new.hash.as_bytes());
    o.prune_kept(8, 7, now);
    assert!(o.kept(&old.hash).is_none(), "past the days limit");
    assert!(o.kept(&new.hash).is_some());
    o.forget("p2");
    assert!(o.kept(&new.hash).is_none(), "the owner deleted it");
    let _ = fs::remove_dir_all(dir);
}
