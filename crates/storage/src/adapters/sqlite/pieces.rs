//! Which pieces the store has, and their bytes.

use std::fs;
use std::path::PathBuf;

use domain::{Kind, Ms, Piece};
use rusqlite::{params, OptionalExtension};

use crate::adapters::error::Result;
use crate::adapters::sqlite::piece_row::{row_piece, PIECE_COLS};
use crate::adapters::sqlite::store::Pieces;

impl Pieces<'_> {
    pub fn has(&self, hash: &str) -> Result<bool> {
        let mut st = self.store.db.prepare_cached("SELECT 1 FROM pieces WHERE hash = ?1")?;
        Ok(st.query_row([hash], |_| Ok(())).optional()?.is_some())
    }

    /// The hashes from `hashes` that this store lacks.
    pub fn missing(&self, hashes: &[String]) -> Result<Vec<String>> {
        let mut out = vec![];
        for h in hashes {
            if !self.has(h)? {
                out.push(h.clone());
            }
        }
        Ok(out)
    }

    pub fn get(&self, hash: &str) -> Result<Option<Piece>> {
        let mut st = self
            .store
            .db
            .prepare_cached(&format!("SELECT {PIECE_COLS} FROM pieces WHERE hash = ?1"))?;
        Ok(st.query_row([hash], row_piece).optional()?)
    }

    /// Path of a locally stored piece on disk (`None` if missing or held on a camera).
    pub fn path(&self, hash: &str) -> Result<Option<PathBuf>> {
        let mut st = self
            .store
            .db
            .prepare_cached("SELECT path FROM pieces WHERE hash = ?1")?;
        let path: Option<String> = st.query_row([hash], |r| r.get(0)).optional()?;
        Ok(path.filter(|p| !p.is_empty()).map(|p| self.store.root.join(p)))
    }

    pub fn read(&self, hash: &str) -> Result<Option<Vec<u8>>> {
        match self.path(hash)? {
            Some(p) => Ok(Some(fs::read(p)?)),
            None => Ok(None),
        }
    }

    /// Pieces of one kind of a camera in `from..to`, oldest first.
    pub fn list(&self, home_id: &str, camera: &str, kind: Kind, from: Ms, to: Ms) -> Result<Vec<Piece>> {
        let mut st = self.store.db.prepare(&format!("SELECT {PIECE_COLS} FROM pieces WHERE home_id = ?1 AND camera = ?2 AND kind = ?3 AND t0 >= ?4 AND t0 < ?5 ORDER BY t0"))?;
        let rows = st.query_map(params![home_id, camera, kind.name(), from, to], row_piece)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// The first and last `t0` of a kind of piece: of one camera, or of the whole store.
    pub fn span(&self, home_id: &str, camera: Option<&str>, kind: Kind) -> Result<(Option<Ms>, Option<Ms>)> {
        Ok(self.store.db.query_row(
            "SELECT min(t0), max(t0) FROM pieces WHERE home_id = ?1 AND (?2 IS NULL OR camera = ?2) AND kind = ?3",
            params![home_id, camera, kind.name()],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?)
    }

    /// The oldest video whose bytes this store holds (held entries, kept elsewhere, left out).
    pub fn oldest_video(&self, home_id: &str) -> Result<Option<Ms>> {
        Ok(self.store.db.query_row(
            "SELECT min(t0) FROM pieces WHERE home_id = ?1 AND kind = 'chunk' AND path != ''",
            params![home_id],
            |r| r.get(0),
        )?)
    }
}
