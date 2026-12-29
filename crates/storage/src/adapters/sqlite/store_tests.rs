//! Pieces put in, read, forwarded, and found again when the index is lost.

use std::fs;

use domain::Kind;

use crate::adapters::sqlite::test_store::{put_recording, tmp};
use crate::Store;

#[test]
fn put_query_forward_and_rebuild() {
    let root = tmp("basic");
    let s = Store::open(&root).unwrap();
    let t = 1_796_845_997_000;
    let pieces = put_recording(&s, t, 1);
    // duplicates and corrupt bytes
    assert!(!s.pieces().put(&pieces[0], &[1, 1, 2, 3]).unwrap());
    assert!(s.pieces().put(&pieces[1], b"other bytes").is_err());
    let ps = s.recordings().list("home", "kitchen", t - 1, t + 1).unwrap();
    assert_eq!(ps.len(), 1);
    assert_eq!(ps[0].rev, 1, "the newer record wins");
    assert_eq!(ps[0].end, t + 5001);
    let video = s.recordings().video("home", "kitchen", &ps[0].id).unwrap();
    assert_eq!(
        video.iter().map(|p| (p.kind, p.seq)).collect::<Vec<_>>(),
        vec![(Kind::Init, 0), (Kind::Chunk, 1), (Kind::Chunk, 2), (Kind::Chunk, 3)]
    );
    assert_eq!(s.pieces().read(&video[2].hash).unwrap().unwrap(), vec![1, 9, 1]);
    // forwarding: records and pictures first
    let todo = s.forwarding().pending(100).unwrap();
    assert_eq!(todo.len(), 7);
    assert!(matches!(todo[0].kind, Kind::Recording | Kind::Picture));
    let sent: Vec<String> = todo[..3].iter().map(|p| p.hash.clone()).collect();
    s.forwarding().sent(&sent).unwrap();
    assert_eq!(s.forwarding().count().unwrap(), 4);
    assert_eq!(
        s.pieces().missing(&[pieces[0].hash.clone(), "f".repeat(64)]).unwrap(),
        vec!["f".repeat(64)]
    );
    // lose the index, rebuild from the files
    drop(s);
    for f in ["index.sqlite", "index.sqlite-wal", "index.sqlite-shm"] {
        let _ = fs::remove_file(root.join(f));
    }
    let s = Store::open(&root).unwrap();
    assert_eq!(s.rebuild().unwrap(), 7);
    let ps = s.recordings().list("home", "kitchen", t - 1, t + 1).unwrap();
    assert_eq!((ps.len(), ps[0].rev), (1, 1));
    assert_eq!(s.recordings().video("home", "kitchen", &ps[0].id).unwrap().len(), 4);
    fs::remove_dir_all(&root).unwrap();
}
