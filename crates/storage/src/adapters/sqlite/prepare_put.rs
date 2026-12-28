//! A piece written to the disk without a lock on the store, then committed into it.

use std::fs;
use std::path::{Path, PathBuf};

use domain::{Piece, Recording};
use rusqlite::params;

use crate::adapters::error::{Error, Result};
use crate::adapters::sqlite::store::Store;
use crate::models::record::record;
use crate::models::safe_id::safe_id;

/// A piece already validated (ids, size, SHA-256) and written to a temporary `.part` file
/// outside the store lock, ready to be committed atomically by [`Store::commit_put`].
pub struct PreparedPiece {
    pub(super) piece: Piece,
    pub(super) rel: PathBuf,
    final_path: PathBuf,
    tmp_path: PathBuf,
    pub(crate) record: Option<(Recording, String)>,
    committed: bool,
}

impl Drop for PreparedPiece {
    fn drop(&mut self) {
        if !self.committed {
            let _ = fs::remove_file(&self.tmp_path);
        }
    }
}

static PART_SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

impl Store {
    /// Validate a piece (safe ids, size, SHA-256) and write its bytes to a temporary `.part` file
    /// under `root` without holding a database lock. Pass the result to [`Self::commit_put`].
    pub fn prepare_put(root: &Path, p: &Piece, bytes: &[u8]) -> Result<PreparedPiece> {
        if !safe_id(&p.home_id) || !safe_id(&p.camera) || p.recording.as_deref().is_some_and(|x| !safe_id(x)) {
            return Err(Error::Corrupt(format!("unsafe id in piece {}", p.hash)));
        }
        if bytes.len() as u64 != p.size || domain::hash(bytes) != p.hash {
            return Err(Error::Corrupt(format!("piece {} does not match its bytes", p.hash)));
        }
        let rel = Self::rel_path(p);
        let final_path = root.join(&rel);
        fs::create_dir_all(final_path.parent().expect("piece paths have a parent"))?;
        let seq = PART_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let tmp_path = final_path.with_extension(format!("part.{}.{seq}", std::process::id()));
        fs::write(&tmp_path, bytes)?;
        let record = record(p, bytes);
        Ok(PreparedPiece {
            piece: p.clone(),
            rel,
            final_path,
            tmp_path,
            record,
            committed: false,
        })
    }

    /// Commit a piece prepared by [`Self::prepare_put`] into the store. Returns `false` if it was
    /// already present (or past a closed video / older recap), cleaning up the temp file.
    pub fn commit_put(&mut self, mut prepared: PreparedPiece) -> Result<bool> {
        let p = &prepared.piece;
        if self.has(&p.hash)? || self.past_video(p)? || self.older_recap(p)? {
            return Ok(false);
        }
        fs::rename(&prepared.tmp_path, &prepared.final_path)?;
        prepared.committed = true;
        self.index_with_record(p, &prepared.rel.to_string_lossy(), prepared.record.as_ref())?;
        if let Some((rec, _)) = &prepared.record {
            self.prune_video(rec)?;
        }
        if p.kind.is_recap() {
            // a rebuild replaces the day's older recap
            let rows =
                self.rows("SELECT hash, path FROM pieces WHERE home_id = ?1 AND camera = ?2 AND kind = ?3 AND t0 = ?4 AND seq < ?5", params![p.home_id, p.camera, p.kind.name(), p.t0, p.seq])?;
            self.delete_rows(&rows)?;
        }
        Ok(true)
    }
}
