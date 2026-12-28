//! What the next store (the server) still lacks.

use domain::Piece;

use crate::adapters::error::Result;
use crate::adapters::sqlite::piece_row::{row_piece, PIECE_COLS};
use crate::adapters::sqlite::store::Forwarding;

impl Forwarding<'_> {
    /// Pieces not yet acknowledged by the next store (the server), oldest first: recording records
    /// and pictures before video, so the viewer on the server sees a recording as soon as possible.
    pub fn pending(&self, limit: usize) -> Result<Vec<Piece>> {
        let mut st = self.store.db.prepare(&format!("SELECT {PIECE_COLS} FROM pieces WHERE forwarded = 0 ORDER BY kind NOT IN ('recording', 'picture'), t0 LIMIT ?1"))?;
        let rows = st.query_map([limit as i64], row_piece)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn sent(&self, hashes: &[String]) -> Result<()> {
        let tx = self.store.db.unchecked_transaction()?;
        for h in hashes {
            tx.execute("UPDATE pieces SET forwarded = 1 WHERE hash = ?1", [h])?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn count(&self) -> Result<u64> {
        Ok(self
            .store
            .db
            .query_row("SELECT count(*) FROM pieces WHERE forwarded = 0", [], |r| {
                r.get::<_, i64>(0)
            })? as u64)
    }
}
