//! One home a folder, its index anywhere.

use std::fs;

use domain::{Kind, Piece};

use crate::adapters::sqlite::store_tests::tmp;
use crate::{claim_folder, Store};

#[test]
fn a_home_folder_with_its_index_elsewhere() {
    let (root, index) = (tmp("folder"), tmp("folder-index").join("index.sqlite"));
    claim_folder(&root, "home").unwrap();
    claim_folder(&root, "home").unwrap();
    assert!(claim_folder(&root, "other").is_err(), "one home per folder");
    let s = Store::open_with(&root, Some(&index)).unwrap();
    assert!(
        !root.join("index.sqlite").exists() && index.exists(),
        "the index lives elsewhere"
    );
    let p = Piece::new(
        "home",
        "desk",
        Kind::Chunk,
        1_796_845_997_250,
        1_796_845_999_250,
        Some("p1"),
        1,
        b"video",
    );
    assert!(s.pieces().put(&p, b"video").unwrap());
    assert_eq!(s.pieces().read(&p.hash).unwrap().unwrap(), b"video");
    fs::remove_dir_all(&root).unwrap();
    fs::remove_dir_all(index.parent().unwrap()).unwrap();
}
