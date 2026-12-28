//! A piece's outbox name gives the same piece back.

use crate::models::kind::Kind;
use crate::models::piece::Piece;

#[test]
fn an_outbox_name_gives_the_piece_back() {
    let chunk = Piece::new("home", "door", Kind::Chunk, 1_000, 2_000, Some("r1"), 3, b"bytes");
    let name = chunk.outbox_name();
    assert_eq!(name, format!("1000_2000_chunk_r1_3_{}", chunk.hash));
    assert_eq!(Piece::from_outbox_name("home", "door", &name, chunk.size), Some(chunk));
    let still = Piece::new("home", "door", Kind::Still, 5, 5, None, 0, b"jpeg");
    assert_eq!(
        Piece::from_outbox_name("home", "door", &still.outbox_name(), still.size),
        Some(still)
    );
    assert_eq!(Piece::from_outbox_name("home", "door", "not_a_piece", 1), None);
}
