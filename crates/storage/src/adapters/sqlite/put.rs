//! A new piece: its file, its entry in the index, and what it replaces.

use std::fs;
use std::path::PathBuf;

use domain::{Kind, Piece, Recording};
use rusqlite::params;

use crate::adapters::error::{Error, Result};
use crate::adapters::sqlite::store::Pieces;
use crate::models::record::record;
use crate::models::safe_id::safe_id;

impl Pieces<'_> {
    pub(super) fn rel_path(p: &Piece) -> PathBuf {
        PathBuf::from(&p.home_id)
            .join(&p.camera)
            .join(p.day_path())
            .join(p.file_name())
    }

    /// List a piece whose bytes stay on the camera ([`Piece::held`]; video only). Returns
    /// `false` if it was already there.
    pub fn put_held(&self, p: &Piece) -> Result<bool> {
        if !p.kind.is_video() {
            return Err(Error::Corrupt(format!("piece {} cannot be held on a camera", p.hash)));
        }
        self.put_without_bytes(p)
    }

    /// List a piece whose bytes are kept in external storage (video, pictures and stills). Returns
    /// `false` if it was already there.
    pub fn put_external(&self, p: &Piece) -> Result<bool> {
        if !p.kind.is_video() && !matches!(p.kind, Kind::Picture | Kind::Still) {
            return Err(Error::Corrupt(format!("piece {} must be stored on this disk", p.hash)));
        }
        self.put_without_bytes(p)
    }

    fn put_without_bytes(&self, p: &Piece) -> Result<bool> {
        if !safe_id(&p.home_id) || !safe_id(&p.camera) || p.recording.as_deref().is_some_and(|x| !safe_id(x)) {
            return Err(Error::Corrupt(format!("unsafe id in piece {}", p.hash)));
        }
        if self.has(&p.hash)? || self.past_video(p)? {
            return Ok(false);
        }
        self.index(p, "", &[])?;
        Ok(true)
    }

    /// Store a piece. Returns `false` if it was already there. The bytes must match the hash.
    pub fn put(&self, p: &Piece, bytes: &[u8]) -> Result<bool> {
        if !safe_id(&p.home_id) || !safe_id(&p.camera) || p.recording.as_deref().is_some_and(|x| !safe_id(x)) {
            return Err(Error::Corrupt(format!("unsafe id in piece {}", p.hash)));
        }
        if !p.matches(bytes) {
            return Err(Error::Corrupt(format!("piece {} does not match its bytes", p.hash)));
        }
        if self.has(&p.hash)? || self.past_video(p)? || self.older_recap(p)? {
            return Ok(false);
        }
        let rel = Self::rel_path(p);
        let path = self.store.root.join(&rel);
        fs::create_dir_all(path.parent().expect("piece paths have a parent"))?;
        let tmp = path.with_extension("part");
        fs::write(&tmp, bytes)?;
        fs::rename(&tmp, &path)?;
        self.index(p, &rel.to_string_lossy(), bytes)?;
        if let Some((rec, _)) = record(p, bytes) {
            self.prune_video(&rec)?;
        }
        if p.kind.is_recap() {
            // a rebuild replaces the day's older recap
            let rows =
                self.store.rows("SELECT hash, path FROM pieces WHERE home_id = ?1 AND camera = ?2 AND kind = ?3 AND t0 = ?4 AND seq < ?5", params![p.home_id, p.camera, p.kind.name(), p.t0, p.seq])?;
            self.delete_rows(&rows)?;
        }
        Ok(true)
    }

    pub(crate) fn index(&self, p: &Piece, rel: &str, bytes: &[u8]) -> Result<()> {
        let rec = record(p, bytes);
        self.index_with_record(p, rel, rec.as_ref())
    }

    pub(super) fn index_with_record(&self, p: &Piece, rel: &str, rec: Option<&(Recording, String)>) -> Result<()> {
        let tx = self.store.db.unchecked_transaction()?;
        tx.execute(
            "INSERT OR IGNORE INTO pieces (hash, home_id, camera, kind, t0, t1, recording, seq, size, path) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
            params![p.hash, p.home_id, p.camera, p.kind.name(), p.t0, p.t1, p.recording, p.seq, p.size as i64, rel],
        )?;
        if let Some((rec, json)) = rec {
            tx.execute(
                "INSERT INTO recordings (home_id, camera, id, rev, start, end, json) VALUES (?1,?2,?3,?4,?5,?6,?7)
                 ON CONFLICT (home_id, camera, id) DO UPDATE SET rev = excluded.rev, start = excluded.start, end = excluded.end, json = excluded.json
                 WHERE excluded.rev >= recordings.rev",
                params![rec.home_id, rec.camera, rec.id, rec.rev, rec.start, rec.end, json],
            )?;
        }
        tx.commit()?;
        Ok(())
    }
}
