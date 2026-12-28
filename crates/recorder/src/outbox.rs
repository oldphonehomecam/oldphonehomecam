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
    dir: PathBuf,
    kept: PathBuf,
    home_id: String,
    camera: String,
}

fn name(p: &Piece) -> String {
    format!("{}_{}_{}_{}_{}_{}", p.t0, p.t1, p.kind.name(), p.recording.as_deref().unwrap_or("-"), p.seq, p.hash)
}

fn parse(home_id: &str, camera: &str, name: &str, size: u64) -> Option<Piece> {
    let f: Vec<&str> = name.split('_').collect();
    let [t0, t1, kind, recording, seq, hash] = f[..] else { return None };
    Some(Piece {
        hash: hash.into(),
        home_id: home_id.into(),
        camera: camera.into(),
        kind: Kind::parse(kind)?,
        t0: t0.parse().ok()?,
        t1: t1.parse().ok()?,
        recording: (recording != "-").then(|| recording.to_string()),
        seq: seq.parse().ok()?,
        size,
        held: false,
    })
}

impl Outbox {
    pub fn open(dir: PathBuf, home_id: &str, camera: &str) -> Result<Self, String> {
        let kept = dir.join("kept");
        fs::create_dir_all(&kept).map_err(|e| format!("outbox: {e}"))?;
        Ok(Self { dir, kept, home_id: home_id.into(), camera: camera.into() })
    }

    pub fn put(&self, p: &Piece, bytes: &[u8]) -> Result<(), String> {
        let tmp = self.dir.join(format!(".{}", p.hash));
        fs::write(&tmp, bytes).map_err(|e| format!("outbox: {e}"))?;
        fs::rename(&tmp, self.dir.join(name(p))).map_err(|e| format!("outbox: {e}"))
    }

    pub fn read(&self, p: &Piece) -> Result<Vec<u8>, String> {
        fs::read(self.dir.join(name(p))).map_err(|e| e.to_string())
    }

    /// Gone already is fine (sent, or never written).
    pub fn remove(&self, p: &Piece) {
        let _ = fs::remove_file(self.dir.join(name(p)));
    }

    /// The pieces in a folder, oldest first (a recording's record after its video).
    fn list(&self, dir: &std::path::Path) -> Vec<Piece> {
        let mut list: Vec<Piece> = fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| {
                let n = e.file_name().to_string_lossy().to_string();
                let m = e.metadata().ok().filter(fs::Metadata::is_file)?;
                parse(&self.home_id, &self.camera, &n, m.len())
            })
            .collect();
        list.sort_by_key(|p| (p.t0, p.kind == Kind::Recording, p.seq));
        list
    }

    /// A sent video, kept for the home: moved out of the way of sending.
    pub fn keep(&self, p: &Piece) {
        let _ = fs::rename(self.dir.join(name(p)), self.kept.join(name(p)));
    }

    /// A kept video's bytes, by hash.
    pub fn kept(&self, hash: &str) -> Option<Vec<u8>> {
        let p = self.list(&self.kept).into_iter().find(|p| p.hash == hash)?;
        fs::read(self.kept.join(name(&p))).ok()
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
            let _ = fs::remove_file(self.kept.join(name(&p)));
            total -= p.size;
        }
    }

    /// The owner deleted a recording: whatever of it is waiting or kept goes.
    pub fn forget(&self, recording: &str) {
        for dir in [&self.dir, &self.kept] {
            for p in self.list(dir).into_iter().filter(|p| p.recording.as_deref() == Some(recording)) {
                let _ = fs::remove_file(dir.join(name(&p)));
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pieces_go_in_and_out() {
        let dir = std::env::temp_dir().join(format!("recorder-outbox-{}", std::process::id()));
        let o = Outbox::open(dir.clone(), "home", "k-1").unwrap();
        let a = Piece::new("home", "k-1", Kind::Still, 10, 10, None, 0, b"abc");
        let b = Piece::new("home", "k-1", Kind::Chunk, 5, 7, Some("p1"), 1, b"defg");
        o.put(&a, b"abc").unwrap();
        o.put(&b, b"defg").unwrap();
        let (list, total) = o.ready();
        assert_eq!(list.iter().map(|p| p.hash.clone()).collect::<Vec<_>>(), vec![b.hash.clone(), a.hash]);
        assert_eq!(total, 7);
        assert_eq!(o.read(&list[0]).unwrap(), b"defg");
        o.remove(&b);
        assert_eq!(o.ready().0.len(), 1);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn sent_videos_are_kept_until_a_limit_or_a_delete() {
        let dir = std::env::temp_dir().join(format!("recorder-kept-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let o = Outbox::open(dir.clone(), "home", "k-1").unwrap();
        let day = 86_400_000;
        let now = 100 * day;
        let old = Piece::new("home", "k-1", Kind::Chunk, now - 10 * day, now - 10 * day + 2000, Some("p1"), 1, b"old");
        let new = Piece::new("home", "k-1", Kind::Chunk, now - 1000, now, Some("p2"), 1, b"new");
        for p in [&old, &new] {
            o.put(p, p.hash.as_bytes()).unwrap();
            o.keep(p);
        }
        assert!(o.ready().0.is_empty(), "kept videos are not offered again");
        assert_eq!(o.kept(&new.hash).unwrap(), new.hash.as_bytes());
        o.prune_kept(8, 7, now);
        assert!(o.kept(&old.hash).is_none(), "past the days limit");
        assert!(o.kept(&new.hash).is_some());
        o.forget("p2");
        assert!(o.kept(&new.hash).is_none(), "the owner deleted it");
        let _ = fs::remove_dir_all(dir);
    }
}
