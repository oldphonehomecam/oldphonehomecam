use crate::*;

#[test]
fn file_names_round_trip() {
    let bytes = b"some chunk";
    let p = Piece::new(
        "home",
        "kitchen",
        Kind::Chunk,
        1_796_845_997_250,
        1_796_845_999_250,
        Some("p1796845990000"),
        3,
        bytes,
    );
    assert_eq!(p.day_path(), "2026/12/09");
    let name = p.file_name();
    assert!(name.starts_with("195317250_2000_chunk_p1796845990000_3_"), "{name}");
    assert_eq!(
        Piece::parse_file_name("home", "kitchen", &p.day_path(), &name, p.size),
        Some(p)
    );
    let still = Piece::new(
        "home",
        "kitchen",
        Kind::Still,
        1_796_845_997_000,
        1_796_845_997_000,
        None,
        0,
        b"jpg",
    );
    assert_eq!(
        Piece::parse_file_name("home", "kitchen", &still.day_path(), &still.file_name(), 3),
        Some(still)
    );
    assert_eq!(
        Piece::parse_file_name("home", "kitchen", "2026/12/09", "garbage.m4s", 1),
        None
    );
}
