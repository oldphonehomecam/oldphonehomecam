//! Deleting: a recording, a camera's video or recaps, the oldest when the disk fills up.

use std::fs;
use std::io;

use domain::{Kind, Ms};
use rusqlite::params;

use crate::adapters::error::Result;
use crate::adapters::sqlite::store::Pieces;

impl Pieces<'_> {
    /// Delete a camera's recaps of `kind` whose day starts in `from..to`; returns bytes freed.
    pub fn delete_recaps(&self, home_id: &str, camera: &str, kind: Kind, from: Ms, to: Ms) -> Result<u64> {
        let rows = self.store.rows(
            "SELECT hash, path FROM pieces WHERE home_id = ?1 AND camera = ?2 AND kind = ?3 AND t0 >= ?4 AND t0 < ?5",
            params![home_id, camera, kind.name(), from, to],
        )?;
        self.delete_rows(&rows)
    }

    pub(super) fn delete_rows(&self, rows: &[(String, String)]) -> Result<u64> {
        let mut freed = 0;
        let tx = self.store.db.unchecked_transaction()?;
        for (hash, rel) in rows {
            if rel.is_empty() {
                // held on the camera: only the entry goes
                tx.execute("DELETE FROM pieces WHERE hash = ?1", [hash])?;
                continue;
            }
            let path = self.store.root.join(rel);
            freed += fs::metadata(&path).map_or(0, |m| m.len());
            match fs::remove_file(&path) {
                Ok(()) => {}
                Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                Err(e) => return Err(e.into()),
            }
            tx.execute("DELETE FROM pieces WHERE hash = ?1", [hash])?;
        }
        tx.commit()?;
        Ok(freed)
    }

    /// Delete a camera's video (chunks, init segments, recap videos) recorded before `before`:
    /// what this store holds, or with `held` the entries of video held on the camera. With
    /// `forwarded_only`, only what the next store has acknowledged. Returns bytes freed.
    pub fn delete_video(
        &self,
        home_id: &str,
        camera: &str,
        before: Ms,
        forwarded_only: bool,
        held: bool,
    ) -> Result<u64> {
        let rows: Vec<(String, String)> = {
            let mut st = self.store.db.prepare(
                "SELECT hash, path FROM pieces WHERE home_id = ?1 AND camera = ?2 AND kind IN ('chunk', 'init', 'recap_video') AND t0 < ?3 AND (?4 = 0 OR forwarded = 1) AND (path = '') = ?5",
            )?;
            let r = st.query_map(params![home_id, camera, before, i64::from(forwarded_only), held], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })?;
            r.collect::<rusqlite::Result<_>>()?
        };
        self.delete_rows(&rows)
    }

    /// Delete oldest pieces until `free_bytes()` is at least `floor`. Video first; pictures and
    /// recording records only when no video is left. Returns bytes freed.
    pub fn keep_floor(&self, floor: u64, free_bytes: impl Fn() -> io::Result<u64>) -> Result<u64> {
        let mut freed = 0;
        while free_bytes()? < floor {
            let oldest = |kinds: &str| -> Result<Vec<(String, String)>> {
                let mut st = self.store.db.prepare(&format!(
                    "SELECT hash, path FROM pieces WHERE kind IN ({kinds}) ORDER BY t0 LIMIT 50"
                ))?;
                let r = st.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?;
                Ok(r.collect::<rusqlite::Result<_>>()?)
            };
            // day recap pictures stay: they are small and all that is left of old days
            let mut batch = oldest("'chunk', 'init', 'still', 'recap_video'")?;
            if batch.is_empty() {
                batch = oldest("'picture', 'recording'")?;
            }
            if batch.is_empty() {
                break;
            }
            freed += self.delete_rows(&batch)?;
            self.store.db.execute(
                "DELETE FROM recordings WHERE NOT EXISTS (SELECT 1 FROM pieces p WHERE p.kind = 'recording' AND p.home_id = recordings.home_id AND p.camera = recordings.camera AND p.recording = recordings.id)",
                [],
            )?;
        }
        Ok(freed)
    }
}
