//! Pieces waiting for the home computer, as files: `<dir>/<t0>_<t1>_<kind>_<recording|->_<seq>_<hash>` (the
//! web camera's names). A piece is written under a temporary name and renamed when complete.
//! When the home keeps video on the camera, sent videos move to `<dir>/kept/`, where the home computer
//! asks for them when someone watches, until the cap, the days limit or the disk floor.

use std::fs;
use std::path::PathBuf;

use domain::{Kind, Piece};

/// Most bytes the outbox keeps; past it, the oldest go first.
pub const CAP: u64 = 2 << 30;

pub struct Outbox {
    pub(crate) dir: PathBuf,
    pub(crate) kept: PathBuf,
    pub(crate) home_id: String,
    pub(crate) camera: String,
}

impl Outbox {
    pub fn open(dir: PathBuf, home_id: &str, camera: &str) -> Result<Self, String> {
        let kept = dir.join("kept");
        fs::create_dir_all(&kept).map_err(|e| format!("outbox: {e}"))?;
        Ok(Self {
            dir,
            kept,
            home_id: home_id.into(),
            camera: camera.into(),
        })
    }

    pub fn put(&self, p: &Piece, bytes: &[u8]) -> Result<(), String> {
        let tmp = self.dir.join(format!(".{}", p.hash));
        fs::write(&tmp, bytes).map_err(|e| format!("outbox: {e}"))?;
        fs::rename(&tmp, self.dir.join(p.outbox_name())).map_err(|e| format!("outbox: {e}"))
    }

    pub fn read(&self, p: &Piece) -> Result<Vec<u8>, String> {
        fs::read(self.dir.join(p.outbox_name())).map_err(|e| e.to_string())
    }

    /// Gone already is fine (sent, or never written).
    pub fn remove(&self, p: &Piece) {
        let _ = fs::remove_file(self.dir.join(p.outbox_name()));
    }

    /// The pieces in a folder, oldest first (a recording's record after its video).
    pub(crate) fn list(&self, dir: &std::path::Path) -> Vec<Piece> {
        let mut list: Vec<Piece> = fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| {
                let n = e.file_name().to_string_lossy().to_string();
                let m = e.metadata().ok().filter(fs::Metadata::is_file)?;
                Piece::from_outbox_name(&self.home_id, &self.camera, &n, m.len())
            })
            .collect();
        list.sort_by_key(|p| (p.t0, p.kind == Kind::Recording, p.seq));
        list
    }

    /// A sent video, kept for the home: moved out of the way of sending.
    pub fn keep(&self, p: &Piece) {
        let _ = fs::rename(self.dir.join(p.outbox_name()), self.kept.join(p.outbox_name()));
    }

    /// A kept video's bytes, by hash.
    pub fn kept(&self, hash: &str) -> Option<Vec<u8>> {
        let p = self.list(&self.kept).into_iter().find(|p| p.hash == hash)?;
        fs::read(self.kept.join(p.outbox_name())).ok()
    }

    /// Delete kept videos, oldest first, past `gb`, older than `days` (0: no limit), or while the
    /// disk has less free than the floor (10% of it, at least 1 GB).
    pub fn prune_kept(&self, gb: u32, days: u32, now: domain::Ms) {
        let list = self.list(&self.kept);
        let mut total: u64 = list.iter().map(|p| p.size).sum();
        let low_disk = || platform::disk_space(&self.kept).is_ok_and(|(free, all)| free < (all / 10).max(1 << 30));
        for p in list {
            let old = days > 0 && p.t0 < now - i64::from(days) * 86_400_000;
            if !(old || total > u64::from(gb) << 30 || low_disk()) {
                break;
            }
            let _ = fs::remove_file(self.kept.join(p.outbox_name()));
            total -= p.size;
        }
    }

    /// The owner deleted a recording: whatever of it is waiting or kept goes.
    pub fn forget(&self, recording: &str) {
        for dir in [&self.dir, &self.kept] {
            for p in self
                .list(dir)
                .into_iter()
                .filter(|p| p.recording.as_deref() == Some(recording))
            {
                let _ = fs::remove_file(dir.join(p.outbox_name()));
            }
        }
    }

    /// Pieces to send, oldest first (a recording's record after its video), and the outbox's size.
    /// Over [`CAP`], the oldest are deleted.
    pub fn ready(&self) -> (Vec<Piece>, u64) {
        let mut list = self.list(&self.dir);
        let mut total: u64 = list.iter().map(|p| p.size).sum();
        while total > CAP && !list.is_empty() {
            let p = list.remove(0);
            self.remove(&p);
            total -= p.size;
        }
        (list, total)
    }
}
