//! A store in a folder of the test's own, with recordings put in.

use std::fs;
use std::path::PathBuf;

use domain::{Kind, Ms, Piece, Recording};

use crate::Store;

pub(super) fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("store-test-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    d
}

pub(super) fn recording(id: &str, start: Ms, end: Ms, rev: u32, picture: Option<String>) -> Recording {
    Recording {
        id: id.into(),
        home_id: "home".into(),
        camera: "kitchen".into(),
        start,
        end,
        open: false,
        rev,
        kind: "motion".into(),
        peak_pct: 3.0,
        moving_frames: 9,
        boxes: vec![[0.1, 0.1, 0.3, 0.4]],
        picture,
        codec: Some("avc1.640028".into()),
        width: 1280,
        height: 720,
        video_end: None,
        recognition: None,
    }
}

pub(super) fn put_recording(s: &Store, start: Ms, tag: u8) -> Vec<Piece> {
    let id = Recording::id_for(start);
    let mut out = vec![];
    let pic = vec![tag, 1, 2, 3];
    let pp = Piece::new(
        "home",
        "kitchen",
        Kind::Picture,
        start + 1000,
        start + 1000,
        Some(&id),
        0,
        &pic,
    );
    s.pieces().put(&pp, &pic).unwrap();
    out.push(pp.clone());
    let init = vec![tag, 0];
    let ip = Piece::new(
        "home",
        "kitchen",
        Kind::Init,
        start - 10_000,
        start - 10_000,
        Some(&id),
        0,
        &init,
    );
    s.pieces().put(&ip, &init).unwrap();
    out.push(ip);
    for i in 0..3u32 {
        let c = vec![tag, 9, i as u8];
        let cp = Piece::new(
            "home",
            "kitchen",
            Kind::Chunk,
            start - 10_000 + Ms::from(i) * 2000,
            start - 8000 + Ms::from(i) * 2000,
            Some(&id),
            i + 1,
            &c,
        );
        s.pieces().put(&cp, &c).unwrap();
        out.push(cp);
    }
    for rev in 0..2 {
        let rec = serde_json::to_vec(&recording(
            &id,
            start,
            start + 5000 + Ms::from(rev),
            rev,
            Some(pp.hash.clone()),
        ))
        .unwrap();
        let rp = Piece::new(
            "home",
            "kitchen",
            Kind::Recording,
            start,
            start + 5000,
            Some(&id),
            rev,
            &rec,
        );
        s.pieces().put(&rp, &rec).unwrap();
        out.push(rp);
    }
    out
}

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
