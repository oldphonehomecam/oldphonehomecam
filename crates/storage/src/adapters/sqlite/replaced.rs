//! Pieces that come too late, and those a newer one replaces.

use domain::{Kind, Piece, Recording};
use rusqlite::params;

use crate::adapters::error::Result;
use crate::adapters::sqlite::store::Pieces;

impl Pieces<'_> {
    /// A recap older than the one this store has for that day.
    pub(super) fn older_recap(&self, p: &Piece) -> Result<bool> {
        if !p.kind.is_recap() {
            return Ok(false);
        }
        let n: i64 = self.store.db.query_row(
            "SELECT COUNT(*) FROM pieces WHERE home_id = ?1 AND camera = ?2 AND kind = ?3 AND t0 = ?4 AND seq >= ?5",
            params![p.home_id, p.camera, p.kind.name(), p.t0, p.seq],
            |r| r.get(0),
        )?;
        Ok(n > 0)
    }

    /// A chunk that starts after its recording's video ended (the camera sent it before it knew).
    pub(super) fn past_video(&self, p: &Piece) -> Result<bool> {
        let (Kind::Chunk, Some(recording)) = (p.kind, &p.recording) else {
            return Ok(false);
        };
        Ok(self
            .store
            .recordings()
            .get(&p.home_id, &p.camera, recording)?
            .and_then(|r| r.video_end)
            .is_some_and(|end| p.t0 > end))
    }

    /// Delete the chunks of a closed recording past its video's end.
    pub(super) fn prune_video(&self, rec: &Recording) -> Result<()> {
        let Some(end) = rec.video_end.filter(|_| !rec.open) else {
            return Ok(());
        };
        let rows = self.store.rows("SELECT hash, path FROM pieces WHERE home_id = ?1 AND camera = ?2 AND recording = ?3 AND kind = 'chunk' AND t0 > ?4", params![rec.home_id, rec.camera, rec.id, end])?;
        self.delete_rows(&rows).map(|_| ())
    }
}
