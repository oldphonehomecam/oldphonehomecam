//! What goes first when the disk fills up.

use std::fs;
use std::path::Path;

use domain::{Ms, Recording};
use rusqlite::Connection;

use crate::adapters::sqlite::store_tests::{put_recording, tmp};
use crate::Store;

#[test]
fn floor_deletes_video_before_pictures_and_owner_delete_is_local() {
    let root = tmp("floor");
    let s = Store::open(&root).unwrap();
    let (a, b) = (1_796_000_000_000, 1_796_100_000_000);
    put_recording(&s, a, 1);
    put_recording(&s, b, 2);
    // pretend each deleted piece frees one unit; we need 5 units, video alone has 8
    let before = s_count(&root);
    s.pieces().keep_floor(5, || Ok(before - s_count(&root))).unwrap();
    let kinds: Vec<String> = {
        let mut st = s.db.prepare("SELECT kind FROM pieces ORDER BY t0").unwrap();
        st.query_map([], |r| r.get(0)).unwrap().map(|x| x.unwrap()).collect()
    };
    assert!(
        kinds.iter().filter(|k| *k == "picture" || *k == "recording").count() == 6,
        "{kinds:?}"
    );
    assert_eq!(s.recordings().list("home", "kitchen", 0, Ms::MAX).unwrap().len(), 2);
    s.recordings().delete("home", "kitchen", &Recording::id_for(b)).unwrap();
    assert_eq!(s.recordings().list("home", "kitchen", 0, Ms::MAX).unwrap().len(), 1);
    fs::remove_dir_all(&root).unwrap();
}

fn s_count(root: &Path) -> u64 {
    let c = Connection::open(root.join("index.sqlite")).unwrap();
    c.query_row("SELECT count(*) FROM pieces", [], |r| r.get::<_, i64>(0))
        .unwrap() as u64
}
