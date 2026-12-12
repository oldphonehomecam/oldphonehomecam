//! Pieces waiting for the agent, as files: `<dir>/<t0>_<t1>_<kind>_<period|->_<seq>_<hash>` (the
//! web camera's names). A piece is written under a temporary name and renamed when complete.

use std::fs;
use std::path::PathBuf;

use proto::{Kind, Piece};

/// Most bytes the outbox keeps; past it, the oldest go first.
pub const CAP: u64 = 2 << 30;

pub struct Outbox {
    dir: PathBuf,
    site: String,
    camera: String,
}

fn name(p: &Piece) -> String {
    format!("{}_{}_{}_{}_{}_{}", p.t0, p.t1, p.kind.name(), p.period.as_deref().unwrap_or("-"), p.seq, p.hash)
}

fn parse(site: &str, camera: &str, name: &str, size: u64) -> Option<Piece> {
    let f: Vec<&str> = name.split('_').collect();
    let [t0, t1, kind, period, seq, hash] = f[..] else { return None };
    Some(Piece {
        hash: hash.into(),
        site: site.into(),
        camera: camera.into(),
        kind: Kind::parse(kind)?,
        t0: t0.parse().ok()?,
        t1: t1.parse().ok()?,
        period: (period != "-").then(|| period.to_string()),
        seq: seq.parse().ok()?,
        size,
    })
}

impl Outbox {
    pub fn open(dir: PathBuf, site: &str, camera: &str) -> Result<Outbox, String> {
        fs::create_dir_all(&dir).map_err(|e| format!("outbox: {e}"))?;
        Ok(Outbox { dir, site: site.into(), camera: camera.into() })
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

    /// Pieces to send, oldest first (a period's record after its video), and the outbox's size.
    /// Over [`CAP`], the oldest are deleted.
    pub fn ready(&self) -> (Vec<Piece>, u64) {
        let mut list: Vec<Piece> = fs::read_dir(&self.dir)
            .map(|rd| {
                rd.flatten()
                    .filter_map(|e| {
                        let n = e.file_name().to_string_lossy().to_string();
                        let size = e.metadata().ok()?.len();
                        parse(&self.site, &self.camera, &n, size)
                    })
                    .collect()
            })
            .unwrap_or_default();
        list.sort_by_key(|p| (p.t0, p.kind == Kind::Period, p.seq));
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
        let dir = std::env::temp_dir().join(format!("camcore-outbox-{}", std::process::id()));
        let o = Outbox::open(dir.clone(), "home", "k-1").unwrap();
        let a = Piece::new("home", "k-1", Kind::Still, 10, 10, None, 0, b"abc");
        let b = Piece::new("home", "k-1", Kind::Chunk, 5, 7, Some("p1"), 1, b"defg");
        o.put(&a, b"abc").unwrap();
        o.put(&b, b"defg").unwrap();
        let (list, total) = o.ready();
        assert_eq!(list.iter().map(|p| p.hash.clone()).collect::<Vec<_>>(), vec![b.hash.clone(), a.hash.clone()]);
        assert_eq!(total, 7);
        assert_eq!(o.read(&list[0]).unwrap(), b"defg");
        o.remove(&b);
        assert_eq!(o.ready().0.len(), 1);
        let _ = fs::remove_dir_all(dir);
    }
}
