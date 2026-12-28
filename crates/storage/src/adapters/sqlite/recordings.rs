//! The recordings' records and video.

use domain::{Ms, Piece, Recording};
use rusqlite::{params, OptionalExtension};

use crate::adapters::error::Result;
use crate::adapters::sqlite::piece_row::{row_piece, PIECE_COLS};
use crate::adapters::sqlite::store::Recordings;

impl Recordings<'_> {
    /// Latest record of each recording of a camera that overlaps `from..to`, oldest first.
    pub fn list(&self, home_id: &str, camera: &str, from: Ms, to: Ms) -> Result<Vec<Recording>> {
        let mut st = self.store.db.prepare_cached("SELECT json FROM recordings WHERE home_id = ?1 AND camera = ?2 AND start < ?4 AND end >= ?3 ORDER BY start")?;
        let rows = st.query_map(params![home_id, camera, from, to], |r| r.get::<_, String>(0))?;
        Ok(rows
            .filter_map(|j| j.ok().and_then(|j| serde_json::from_str(&j).ok()))
            .collect())
    }

    pub fn get(&self, home_id: &str, camera: &str, id: &str) -> Result<Option<Recording>> {
        let mut st = self
            .store
            .db
            .prepare_cached("SELECT json FROM recordings WHERE home_id = ?1 AND camera = ?2 AND id = ?3")?;
        let j: Option<String> = st.query_row(params![home_id, camera, id], |r| r.get(0)).optional()?;
        Ok(j.and_then(|j| serde_json::from_str(&j).ok()))
    }

    /// The video of one recording: its init segment(s) and chunks, in order.
    pub fn video(&self, home_id: &str, camera: &str, recording: &str) -> Result<Vec<Piece>> {
        let mut st =
            self.store.db.prepare(&format!("SELECT {PIECE_COLS} FROM pieces WHERE home_id = ?1 AND camera = ?2 AND recording = ?3 AND kind IN ('init', 'chunk') ORDER BY seq, kind = 'chunk', t0"))?;
        let rows = st.query_map(params![home_id, camera, recording], row_piece)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Owner delete of one recording on this store only: its record, picture and video.
    pub fn delete(&self, home_id: &str, camera: &str, recording: &str) -> Result<()> {
        let rows: Vec<(String, String)> = {
            let mut st = self
                .store
                .db
                .prepare("SELECT hash, path FROM pieces WHERE home_id = ?1 AND camera = ?2 AND recording = ?3")?;
            let r = st.query_map(params![home_id, camera, recording], |r| Ok((r.get(0)?, r.get(1)?)))?;
            r.collect::<rusqlite::Result<_>>()?
        };
        // the picture is referenced by hash from the record, not by recording
        let picture = self.get(home_id, camera, recording)?.and_then(|p| p.picture);
        let mut rows = rows;
        if let Some(h) = picture {
            if let Some(path) = self
                .store
                .db
                .query_row("SELECT path FROM pieces WHERE hash = ?1", [&h], |r| {
                    r.get::<_, String>(0)
                })
                .optional()?
            {
                rows.push((h, path));
            }
        }
        self.store.pieces().delete_rows(&rows)?;
        self.store.db.execute(
            "DELETE FROM recordings WHERE home_id = ?1 AND camera = ?2 AND id = ?3",
            params![home_id, camera, recording],
        )?;
        Ok(())
    }
}
