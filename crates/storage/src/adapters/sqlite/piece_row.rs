//! A piece as a row of the index.

use domain::{Kind, Piece};

fn kind_of(s: &str) -> Kind {
    Kind::parse(s).unwrap_or(Kind::Chunk)
}

pub(super) fn row_piece(r: &rusqlite::Row<'_>) -> rusqlite::Result<Piece> {
    Ok(Piece {
        hash: r.get(0)?,
        home_id: r.get(1)?,
        camera: r.get(2)?,
        kind: kind_of(&r.get::<_, String>(3)?),
        t0: r.get(4)?,
        t1: r.get(5)?,
        recording: r.get(6)?,
        seq: r.get(7)?,
        size: r.get::<_, i64>(8)? as u64,
        held: r.get(9)?,
    })
}

/// A held piece (bytes on the camera) has an empty path.
pub(super) const PIECE_COLS: &str = "hash, home_id, camera, kind, t0, t1, recording, seq, size, path = ''";
