//! The recordings' records and video.

use domain::{Ms, Piece, Recording};
use rusqlite::{params, OptionalExtension};

use crate::adapters::error::Result;
use crate::adapters::sqlite::piece_row::{row_piece, PIECE_COLS};
use crate::adapters::sqlite::store::Store;

impl Store {
    /// Latest record of each recording of a camera that overlaps `from..to`, oldest first.
    pub fn recordings(&self, home_id: &str, camera: &str, from: Ms, to: Ms) -> Result<Vec<Recording>> {
        let mut st = self.db.prepare_cached("SELECT json FROM recordings WHERE home_id = ?1 AND camera = ?2 AND start < ?4 AND end >= ?3 ORDER BY start")?;
        let rows = st.query_map(params![home_id, camera, from, to], |r| r.get::<_, String>(0))?;
        Ok(rows
            .filter_map(|j| j.ok().and_then(|j| serde_json::from_str(&j).ok()))
            .collect())
    }

    pub fn recording(&self, home_id: &str, camera: &str, id: &str) -> Result<Option<Recording>> {
        let mut st = self
            .db
            .prepare_cached("SELECT json FROM recordings WHERE home_id = ?1 AND camera = ?2 AND id = ?3")?;
        let j: Option<String> = st.query_row(params![home_id, camera, id], |r| r.get(0)).optional()?;
        Ok(j.and_then(|j| serde_json::from_str(&j).ok()))
    }

    /// The video of one recording: its init segment(s) and chunks, in order.
    pub fn recording_video(&self, home_id: &str, camera: &str, recording: &str) -> Result<Vec<Piece>> {
        let mut st =
            self.db.prepare(&format!("SELECT {PIECE_COLS} FROM pieces WHERE home_id = ?1 AND camera = ?2 AND recording = ?3 AND kind IN ('init', 'chunk') ORDER BY seq, kind = 'chunk', t0"))?;
        let rows = st.query_map(params![home_id, camera, recording], row_piece)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }
}
