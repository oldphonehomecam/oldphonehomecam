//! What each other computer of the home still lacks.

use domain::Piece;
use rusqlite::{params, OptionalExtension};

use crate::adapters::error::Result;
use crate::adapters::sqlite::piece_row::{row_piece, PIECE_COLS};
use crate::adapters::sqlite::store::Computers;

impl Computers<'_> {
    /// Another computer of the home is in: it gets everything this store has, the newest first.
    pub fn add(&self, id: &str) -> Result<()> {
        let tx = self.store.db.unchecked_transaction()?;
        if tx.execute("INSERT OR IGNORE INTO computers (id) VALUES (?1)", [id])? > 0 {
            // the last one in goes first: small things (what happened, pictures) before video
            tx.execute("INSERT OR IGNORE INTO to_computer (computer, hash) SELECT ?1, hash FROM pieces ORDER BY kind NOT IN ('chunk', 'init', 'recap_video'), t0", [id])?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn remove(&self, id: &str) -> Result<()> {
        self.store.db.execute("DELETE FROM computers WHERE id = ?1", [id])?;
        self.store
            .db
            .execute("DELETE FROM to_computer WHERE computer = ?1", [id])?;
        Ok(())
    }

    /// The computers whose needs are kept ([`Store::add_computer`]); none before [`Store::track`].
    pub fn list(&self) -> Result<Vec<String>> {
        if self
            .store
            .db
            .query_row("SELECT 1 FROM sqlite_master WHERE name = 'computers'", [], |_| Ok(()))
            .optional()?
            .is_none()
        {
            return Ok(vec![]);
        }
        let mut st = self.store.db.prepare("SELECT id FROM computers")?;
        let rows = st.query_map([], |r| r.get(0))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// The next pieces another computer lacks, and which of them the server has.
    pub fn pieces_for(&self, id: &str, limit: usize) -> Result<Vec<(Piece, bool)>> {
        let mut st = self.store.db
            .prepare(&format!("SELECT {PIECE_COLS}, forwarded FROM pieces JOIN (SELECT n, hash AS h FROM to_computer WHERE computer = ?1 ORDER BY n DESC LIMIT ?2) ON h = hash ORDER BY n DESC"))?;
        let rows = st.query_map(params![id, limit as i64], |r| Ok((row_piece(r)?, r.get("forwarded")?)))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// How many pieces another computer lacks.
    pub fn lacks(&self, id: &str) -> Result<u64> {
        Ok(self
            .store
            .db
            .query_row("SELECT count(*) FROM to_computer WHERE computer = ?1", [id], |r| {
                r.get::<_, i64>(0)
            })? as u64)
    }

    /// That computer has these: it said so, or sent them.
    pub fn has(&self, id: &str, hashes: &[String]) -> Result<()> {
        let tx = self.store.db.unchecked_transaction()?;
        for h in hashes {
            tx.execute("DELETE FROM to_computer WHERE computer = ?1 AND hash = ?2", [id, h])?;
        }
        tx.commit()?;
        Ok(())
    }
}
