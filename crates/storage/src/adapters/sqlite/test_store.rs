//! A store in a folder of the test's own, with recordings put in.

use std::fs;
use std::path::PathBuf;

use domain::{Kind, Ms, Piece, Recording};

use crate::Store;

/// A folder of the test's own, empty.
pub(super) fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("store-test-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    d
}

/// A closed recording's record in home/kitchen.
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

/// A recording put in at `start`: its picture, init, three chunks and two revisions of its record.
pub(super) fn put_recording(s: &Store, start: Ms, tag: u8) -> Vec<Piece> {
    let id = Recording::id_for(start);
    let put = |kind, t0, t1, seq, bytes: &[u8]| {
        let p = Piece::new("home", "kitchen", kind, t0, t1, Some(&id), seq, bytes);
        s.pieces().put(&p, bytes).unwrap();
        p
    };
    let picture = put(Kind::Picture, start + 1000, start + 1000, 0, &[tag, 1, 2, 3]);
    let init = put(Kind::Init, start - 10_000, start - 10_000, 0, &[tag, 0]);
    let mut out = vec![picture.clone(), init];
    for i in 0..3u32 {
        let t0 = start - 10_000 + Ms::from(i) * 2000;
        out.push(put(Kind::Chunk, t0, t0 + 2000, i + 1, &[tag, 9, i as u8]));
    }
    for rev in 0..2 {
        let rec = recording(
            &id,
            start,
            start + 5000 + Ms::from(rev),
            rev,
            Some(picture.hash.clone()),
        );
        out.push(put(
            Kind::Recording,
            start,
            start + 5000,
            rev,
            &serde_json::to_vec(&rec).unwrap(),
        ));
    }
    out
}
