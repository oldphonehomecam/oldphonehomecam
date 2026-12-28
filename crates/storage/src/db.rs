//! The piece store of a home computer or a server: files under
//! `<root>/<home_id>/<camera>/YYYY/MM/DD/<piece file name>` (UTC) and a SQLite index that can be
//! rebuilt from the file names (`Store::rebuild`). The folder may be a network share, with the
//! index elsewhere (`Store::open_with`); `homecam.json` names the home it belongs to.
//!
//! Retention: keep everything until free disk space falls below the floor (the larger of 10% of
//! the disk and 20 GB), then delete the oldest video first (chunks, init segments, between-recording
//! stills), and recording pictures and records last. Each store applies it on its own; deletes are
//! never sent to other stores.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use domain::{Camera, CameraSettings, Kind, Ms, Piece, Recording};
use rusqlite::{params, Connection, OptionalExtension};

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug)]
pub enum Error {
    Io(io::Error),
    Db(rusqlite::Error),
    /// the bytes don't match the piece's hash or size
    Corrupt(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "{e}"),
            Self::Db(e) => write!(f, "index: {e}"),
            Self::Corrupt(m) => write!(f, "{m}"),
        }
    }
}
impl std::error::Error for Error {}
impl From<io::Error> for Error {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}
impl From<rusqlite::Error> for Error {
    fn from(e: rusqlite::Error) -> Self {
        Self::Db(e)
    }
}

const SCHEMA: &str = "
PRAGMA journal_mode = WAL;
PRAGMA synchronous = NORMAL;
PRAGMA cache_size = -2000;
PRAGMA journal_size_limit = 4194304;
PRAGMA temp_store = MEMORY;
CREATE TABLE IF NOT EXISTS pieces (
  hash TEXT PRIMARY KEY, home_id TEXT NOT NULL, camera TEXT NOT NULL, kind TEXT NOT NULL,
  t0 INTEGER NOT NULL, t1 INTEGER NOT NULL, recording TEXT, seq INTEGER NOT NULL, size INTEGER NOT NULL,
  path TEXT NOT NULL, forwarded INTEGER NOT NULL DEFAULT 0);
CREATE INDEX IF NOT EXISTS pieces_time ON pieces (home_id, camera, kind, t0);
CREATE INDEX IF NOT EXISTS pieces_recording ON pieces (home_id, camera, recording, seq);
CREATE INDEX IF NOT EXISTS pieces_forward ON pieces (forwarded, t0);
CREATE TABLE IF NOT EXISTS recordings (
  home_id TEXT NOT NULL, camera TEXT NOT NULL, id TEXT NOT NULL, rev INTEGER NOT NULL,
  start INTEGER NOT NULL, end INTEGER NOT NULL, json TEXT NOT NULL, PRIMARY KEY (home_id, camera, id));
CREATE INDEX IF NOT EXISTS recordings_time ON recordings (home_id, camera, start);
CREATE TABLE IF NOT EXISTS cameras (
  home_id TEXT NOT NULL, id TEXT NOT NULL, name TEXT NOT NULL, settings TEXT NOT NULL,
  seen INTEGER NOT NULL DEFAULT 0, PRIMARY KEY (home_id, id));
CREATE TABLE IF NOT EXISTS kv (key TEXT PRIMARY KEY, value TEXT NOT NULL);
";

pub struct Store {
    root: PathBuf,
    pub(crate) db: Connection,
}

fn kind_of(s: &str) -> Kind {
    Kind::parse(s).unwrap_or(Kind::Chunk)
}

/// The video's record a recording piece carries, and its JSON. It is of the piece's own home and
/// camera, which whoever let the piece in has checked, whatever the record says: a camera moved to
/// another home still names its old one, and none may write into a home it isn't in.
fn record(p: &Piece, bytes: &[u8]) -> Option<(Recording, String)> {
    if p.kind != Kind::Recording {
        return None;
    }
    let rec: Recording = serde_json::from_slice(bytes).ok()?;
    if rec.home_id == p.home_id && rec.camera == p.camera {
        return Some((rec, String::from_utf8_lossy(bytes).into_owned()));
    }
    let rec = Recording { home_id: p.home_id.clone(), camera: p.camera.clone(), ..rec };
    let json = serde_json::to_string(&rec).ok()?;
    Some((rec, json))
}

pub(crate) fn row_piece(r: &rusqlite::Row<'_>) -> rusqlite::Result<Piece> {
    Ok(Piece {
        hash: r.get(0)?,
        home_id: r.get(1)?,
        camera: r.get(2)?,
        kind: kind_of(&r.get::<_, String>(3)?),
        t0: r.get(4)?,
        t1: r.get(5)?,
        recording: r.get(6)?,
        seq: r.get(7)?,
        size: r.get::<_, i64>(8)? as u64,
        held: r.get(9)?,
    })
}

/// A held piece (bytes on the camera) has an empty path.
pub(crate) const PIECE_COLS: &str = "hash, home_id, camera, kind, t0, t1, recording, seq, size, path = ''";

/// Home and camera ids become folder names: keep them to a safe alphabet.
pub fn safe_id(s: &str) -> bool {
    !s.is_empty() && s.len() <= 64 && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

/// A piece already validated (ids, size, SHA-256) and written to a temporary `.part` file
/// outside the store lock, ready to be committed atomically by [`Store::commit_put`].
pub struct PreparedPiece {
    piece: Piece,
    rel: PathBuf,
    final_path: PathBuf,
    tmp_path: PathBuf,
    record: Option<(Recording, String)>,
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
        Ok(PreparedPiece { piece: p.clone(), rel, final_path, tmp_path, record, committed: false })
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

    pub fn open(root: &Path) -> Result<Self> {
        Self::open_with(root, None)
    }

    /// A store whose index may live elsewhere (`None`: in the folder). A home folder on a
    /// network share keeps its files there and the home computer's index on the home computer's own disk
    /// (SQLite over a share is unsafe).
    pub fn open_with(root: &Path, index: Option<&Path>) -> Result<Self> {
        let index = index.map_or_else(|| root.join("index.sqlite"), Path::to_path_buf);
        fs::create_dir_all(root)?;
        if let Some(dir) = index.parent() {
            fs::create_dir_all(dir)?;
        }
        let db = Connection::open(&index)?;
        // the recorder and the home computer are separate processes writing the same store
        db.busy_timeout(std::time::Duration::from_secs(10))?;
        db.execute_batch(SCHEMA)?;
        Ok(Self { root: root.to_path_buf(), db })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    fn rel_path(p: &Piece) -> PathBuf {
        PathBuf::from(&p.home_id).join(&p.camera).join(p.day_path()).join(p.file_name())
    }

    /// List a piece whose bytes stay on the camera ([`Piece::held`]; video only). Returns
    /// `false` if it was already there.
    pub fn put_held(&mut self, p: &Piece) -> Result<bool> {
        if !safe_id(&p.home_id) || !safe_id(&p.camera) || p.recording.as_deref().is_some_and(|x| !safe_id(x)) || !p.kind.is_video() {
            return Err(Error::Corrupt(format!("piece {} cannot be held on a camera", p.hash)));
        }
        if self.has(&p.hash)? || self.past_video(p)? {
            return Ok(false);
        }
        self.index(p, "", &[])?;
        Ok(true)
    }

    /// Store a piece. Returns `false` if it was already there. The bytes must match the hash.
    pub fn put(&mut self, p: &Piece, bytes: &[u8]) -> Result<bool> {
        if !safe_id(&p.home_id) || !safe_id(&p.camera) || p.recording.as_deref().is_some_and(|x| !safe_id(x)) {
            return Err(Error::Corrupt(format!("unsafe id in piece {}", p.hash)));
        }
        if bytes.len() as u64 != p.size || domain::hash(bytes) != p.hash {
            return Err(Error::Corrupt(format!("piece {} does not match its bytes", p.hash)));
        }
        if self.has(&p.hash)? || self.past_video(p)? || self.older_recap(p)? {
            return Ok(false);
        }
        let rel = Self::rel_path(p);
        let path = self.root.join(&rel);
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
                self.rows("SELECT hash, path FROM pieces WHERE home_id = ?1 AND camera = ?2 AND kind = ?3 AND t0 = ?4 AND seq < ?5", params![p.home_id, p.camera, p.kind.name(), p.t0, p.seq])?;
            self.delete_rows(&rows)?;
        }
        Ok(true)
    }

    /// A recap older than the one this store has for that day.
    fn older_recap(&self, p: &Piece) -> Result<bool> {
        if !p.kind.is_recap() {
            return Ok(false);
        }
        let n: i64 = self.db.query_row(
            "SELECT COUNT(*) FROM pieces WHERE home_id = ?1 AND camera = ?2 AND kind = ?3 AND t0 = ?4 AND seq >= ?5",
            params![p.home_id, p.camera, p.kind.name(), p.t0, p.seq],
            |r| r.get(0),
        )?;
        Ok(n > 0)
    }

    /// Delete a camera's recaps of `kind` whose day starts in `from..to`; returns bytes freed.
    pub fn delete_recaps(&mut self, home_id: &str, camera: &str, kind: Kind, from: Ms, to: Ms) -> Result<u64> {
        let rows = self.rows("SELECT hash, path FROM pieces WHERE home_id = ?1 AND camera = ?2 AND kind = ?3 AND t0 >= ?4 AND t0 < ?5", params![home_id, camera, kind.name(), from, to])?;
        self.delete_rows(&rows)
    }

    fn rows(&self, sql: &str, p: impl rusqlite::Params) -> Result<Vec<(String, String)>> {
        let mut st = self.db.prepare(sql)?;
        let r = st.query_map(p, |r| Ok((r.get(0)?, r.get(1)?)))?;
        Ok(r.collect::<rusqlite::Result<_>>()?)
    }

    /// A chunk that starts after its recording's video ended (the camera sent it before it knew).
    fn past_video(&self, p: &Piece) -> Result<bool> {
        let (Kind::Chunk, Some(recording)) = (p.kind, &p.recording) else { return Ok(false) };
        Ok(self.recording(&p.home_id, &p.camera, recording)?.and_then(|r| r.video_end).is_some_and(|end| p.t0 > end))
    }

    /// Delete the chunks of a closed recording past its video's end.
    fn prune_video(&mut self, rec: &Recording) -> Result<()> {
        let Some(end) = rec.video_end.filter(|_| !rec.open) else { return Ok(()) };
        let rows = self.rows("SELECT hash, path FROM pieces WHERE home_id = ?1 AND camera = ?2 AND recording = ?3 AND kind = 'chunk' AND t0 > ?4", params![rec.home_id, rec.camera, rec.id, end])?;
        self.delete_rows(&rows).map(|_| ())
    }

    fn index(&mut self, p: &Piece, rel: &str, bytes: &[u8]) -> Result<()> {
        let rec = record(p, bytes);
        self.index_with_record(p, rel, rec.as_ref())
    }

    fn index_with_record(&mut self, p: &Piece, rel: &str, rec: Option<&(Recording, String)>) -> Result<()> {
        let tx = self.db.transaction()?;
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

    pub fn has(&self, hash: &str) -> Result<bool> {
        let mut st = self.db.prepare_cached("SELECT 1 FROM pieces WHERE hash = ?1")?;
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

    pub fn piece(&self, hash: &str) -> Result<Option<Piece>> {
        let mut st = self.db.prepare_cached(&format!("SELECT {PIECE_COLS} FROM pieces WHERE hash = ?1"))?;
        Ok(st.query_row([hash], row_piece).optional()?)
    }

    /// Path of a locally stored piece on disk (`None` if missing or held on a camera).
    pub fn path(&self, hash: &str) -> Result<Option<PathBuf>> {
        let mut st = self.db.prepare_cached("SELECT path FROM pieces WHERE hash = ?1")?;
        let path: Option<String> = st.query_row([hash], |r| r.get(0)).optional()?;
        Ok(path.filter(|p| !p.is_empty()).map(|p| self.root.join(p)))
    }

    pub fn read(&self, hash: &str) -> Result<Option<Vec<u8>>> {
        match self.path(hash)? {
            Some(p) => Ok(Some(fs::read(p)?)),
            None => Ok(None),
        }
    }

    /// Latest record of each recording of a camera that overlaps `from..to`, oldest first.
    pub fn recordings(&self, home_id: &str, camera: &str, from: Ms, to: Ms) -> Result<Vec<Recording>> {
        let mut st = self.db.prepare_cached("SELECT json FROM recordings WHERE home_id = ?1 AND camera = ?2 AND start < ?4 AND end >= ?3 ORDER BY start")?;
        let rows = st.query_map(params![home_id, camera, from, to], |r| r.get::<_, String>(0))?;
        Ok(rows.filter_map(|j| j.ok().and_then(|j| serde_json::from_str(&j).ok())).collect())
    }

    pub fn recording(&self, home_id: &str, camera: &str, id: &str) -> Result<Option<Recording>> {
        let mut st = self.db.prepare_cached("SELECT json FROM recordings WHERE home_id = ?1 AND camera = ?2 AND id = ?3")?;
        let j: Option<String> = st.query_row(params![home_id, camera, id], |r| r.get(0)).optional()?;
        Ok(j.and_then(|j| serde_json::from_str(&j).ok()))
    }

    /// Pieces of one kind of a camera in `from..to`, oldest first.
    pub fn pieces(&self, home_id: &str, camera: &str, kind: Kind, from: Ms, to: Ms) -> Result<Vec<Piece>> {
        let mut st = self.db.prepare(&format!("SELECT {PIECE_COLS} FROM pieces WHERE home_id = ?1 AND camera = ?2 AND kind = ?3 AND t0 >= ?4 AND t0 < ?5 ORDER BY t0"))?;
        let rows = st.query_map(params![home_id, camera, kind.name(), from, to], row_piece)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// The first and last `t0` of a kind of piece: of one camera, or of the whole store.
    pub fn span(&self, home_id: &str, camera: Option<&str>, kind: Kind) -> Result<(Option<Ms>, Option<Ms>)> {
        Ok(self
            .db
            .query_row("SELECT min(t0), max(t0) FROM pieces WHERE home_id = ?1 AND (?2 IS NULL OR camera = ?2) AND kind = ?3", params![home_id, camera, kind.name()], |r| Ok((r.get(0)?, r.get(1)?)))?)
    }

    /// The oldest video whose bytes this store holds (held entries, kept elsewhere, left out).
    pub fn oldest_stored_video(&self, home_id: &str) -> Result<Option<Ms>> {
        Ok(self.db.query_row("SELECT min(t0) FROM pieces WHERE home_id = ?1 AND kind = 'chunk' AND path != ''", params![home_id], |r| r.get(0))?)
    }

    /// The video of one recording: its init segment(s) and chunks, in order.
    pub fn recording_video(&self, home_id: &str, camera: &str, recording: &str) -> Result<Vec<Piece>> {
        let mut st =
            self.db.prepare(&format!("SELECT {PIECE_COLS} FROM pieces WHERE home_id = ?1 AND camera = ?2 AND recording = ?3 AND kind IN ('init', 'chunk') ORDER BY seq, kind = 'chunk', t0"))?;
        let rows = st.query_map(params![home_id, camera, recording], row_piece)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Pieces not yet acknowledged by the next store (the server), oldest first: recording records
    /// and pictures before video, so the viewer on the server sees a recording as soon as possible.
    pub fn unforwarded(&self, limit: usize) -> Result<Vec<Piece>> {
        let mut st = self.db.prepare(&format!("SELECT {PIECE_COLS} FROM pieces WHERE forwarded = 0 ORDER BY kind NOT IN ('recording', 'picture'), t0 LIMIT ?1"))?;
        let rows = st.query_map([limit as i64], row_piece)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn mark_forwarded(&mut self, hashes: &[String]) -> Result<()> {
        let tx = self.db.transaction()?;
        for h in hashes {
            tx.execute("UPDATE pieces SET forwarded = 1 WHERE hash = ?1", [h])?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn unforwarded_count(&self) -> Result<u64> {
        Ok(self.db.query_row("SELECT count(*) FROM pieces WHERE forwarded = 0", [], |r| r.get::<_, i64>(0))? as u64)
    }

    // ----- cameras and settings

    pub fn cameras(&self, home_id: &str) -> Result<Vec<Camera>> {
        let mut st = self.db.prepare("SELECT id, name, settings, seen FROM cameras WHERE home_id = ?1 ORDER BY name")?;
        let rows = st.query_map([home_id], |r| {
            Ok(Camera {
                id: r.get(0)?,
                name: r.get(1)?,
                settings: serde_json::from_str(&r.get::<_, String>(2)?).unwrap_or_default(),
                seen: r.get(3)?,
                online: false,
                pending: false,
                talks: false,
                recognises: false,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn camera(&self, home_id: &str, id: &str) -> Result<Option<Camera>> {
        let mut st = self.db.prepare_cached("SELECT id, name, settings, seen FROM cameras WHERE home_id = ?1 AND id = ?2")?;
        Ok(st
            .query_row(params![home_id, id], |r| {
                Ok(Camera {
                    id: r.get(0)?,
                    name: r.get(1)?,
                    settings: serde_json::from_str(&r.get::<_, String>(2)?).unwrap_or_default(),
                    seen: r.get(3)?,
                    online: false,
                    pending: false,
                    talks: false,
                    recognises: false,
                })
            })
            .optional()?)
    }

    /// Add or rename a camera, or change its settings; `seen` is updated when given.
    pub fn upsert_camera(&mut self, home_id: &str, id: &str, name: &str, settings: Option<&CameraSettings>, seen: Option<Ms>) -> Result<Camera> {
        let current = self.camera(home_id, id)?;
        let settings = settings.copied().or_else(|| current.as_ref().map(|c| c.settings)).unwrap_or_default();
        let seen = seen.or_else(|| current.as_ref().map(|c| c.seen)).unwrap_or(0);
        self.db.execute(
            "INSERT INTO cameras (home_id, id, name, settings, seen) VALUES (?1,?2,?3,?4,?5)
             ON CONFLICT (home_id, id) DO UPDATE SET name = excluded.name, settings = excluded.settings, seen = excluded.seen",
            params![home_id, id, name, serde_json::to_string(&settings).expect("settings serialize"), seen],
        )?;
        Ok(Camera { id: id.into(), name: name.into(), settings, seen, online: false, pending: false, talks: false, recognises: false })
    }

    pub fn remove_camera(&mut self, home_id: &str, id: &str) -> Result<()> {
        self.db.execute("DELETE FROM cameras WHERE home_id = ?1 AND id = ?2", params![home_id, id])?;
        Ok(())
    }

    pub fn get(&self, key: &str) -> Result<Option<String>> {
        let mut st = self.db.prepare_cached("SELECT value FROM kv WHERE key = ?1")?;
        Ok(st.query_row([key], |r| r.get(0)).optional()?)
    }

    /// All keys starting with `prefix`, with their values, in key order.
    pub fn get_prefix(&self, prefix: &str) -> Result<Vec<(String, String)>> {
        let mut st = self.db.prepare("SELECT key, value FROM kv WHERE substr(key, 1, length(?1)) = ?1 ORDER BY key")?;
        let rows = st.query_map([prefix], |r| Ok((r.get(0)?, r.get(1)?)))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn delete_key(&mut self, key: &str) -> Result<()> {
        self.db.execute("DELETE FROM kv WHERE key = ?1", [key])?;
        Ok(())
    }

    pub fn set(&mut self, key: &str, value: &str) -> Result<()> {
        self.db.execute("INSERT INTO kv (key, value) VALUES (?1, ?2) ON CONFLICT (key) DO UPDATE SET value = excluded.value", params![key, value])?;
        Ok(())
    }

    // ----- deleting

    fn delete_rows(&mut self, rows: &[(String, String)]) -> Result<u64> {
        let mut freed = 0;
        let tx = self.db.transaction()?;
        for (hash, rel) in rows {
            if rel.is_empty() {
                // held on the camera: only the entry goes
                tx.execute("DELETE FROM pieces WHERE hash = ?1", [hash])?;
                continue;
            }
            let path = self.root.join(rel);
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

    /// Owner delete of one recording on this store only: its record, picture and video.
    pub fn delete_recording(&mut self, home_id: &str, camera: &str, recording: &str) -> Result<()> {
        let rows: Vec<(String, String)> = {
            let mut st = self.db.prepare("SELECT hash, path FROM pieces WHERE home_id = ?1 AND camera = ?2 AND recording = ?3")?;
            let r = st.query_map(params![home_id, camera, recording], |r| Ok((r.get(0)?, r.get(1)?)))?;
            r.collect::<rusqlite::Result<_>>()?
        };
        // the picture is referenced by hash from the record, not by recording
        let picture = self.recording(home_id, camera, recording)?.and_then(|p| p.picture);
        let mut rows = rows;
        if let Some(h) = picture {
            if let Some(path) = self.db.query_row("SELECT path FROM pieces WHERE hash = ?1", [&h], |r| r.get::<_, String>(0)).optional()? {
                rows.push((h, path));
            }
        }
        self.delete_rows(&rows)?;
        self.db.execute("DELETE FROM recordings WHERE home_id = ?1 AND camera = ?2 AND id = ?3", params![home_id, camera, recording])?;
        Ok(())
    }

    /// Delete a camera's video (chunks, init segments, recap videos) recorded before `before`:
    /// what this store holds, or with `held` the entries of video held on the camera. With
    /// `forwarded_only`, only what the next store has acknowledged. Returns bytes freed.
    pub fn delete_video(&mut self, home_id: &str, camera: &str, before: Ms, forwarded_only: bool, held: bool) -> Result<u64> {
        let rows: Vec<(String, String)> = {
            let mut st = self.db.prepare(
                "SELECT hash, path FROM pieces WHERE home_id = ?1 AND camera = ?2 AND kind IN ('chunk', 'init', 'recap_video') AND t0 < ?3 AND (?4 = 0 OR forwarded = 1) AND (path = '') = ?5",
            )?;
            let r = st.query_map(params![home_id, camera, before, i64::from(forwarded_only), held], |r| Ok((r.get(0)?, r.get(1)?)))?;
            r.collect::<rusqlite::Result<_>>()?
        };
        self.delete_rows(&rows)
    }

    /// Delete oldest pieces until `free_bytes()` is at least `floor`. Video first; pictures and
    /// recording records only when no video is left. Returns bytes freed.
    pub fn enforce_floor(&mut self, floor: u64, free_bytes: impl Fn() -> io::Result<u64>) -> Result<u64> {
        let mut freed = 0;
        while free_bytes()? < floor {
            let oldest = |kinds: &str| -> Result<Vec<(String, String)>> {
                let mut st = self.db.prepare(&format!("SELECT hash, path FROM pieces WHERE kind IN ({kinds}) ORDER BY t0 LIMIT 50"))?;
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
            self.db.execute(
                "DELETE FROM recordings WHERE NOT EXISTS (SELECT 1 FROM pieces p WHERE p.kind = 'recording' AND p.home_id = recordings.home_id AND p.camera = recordings.camera AND p.recording = recordings.id)",
                [],
            )?;
        }
        Ok(freed)
    }

    /// Rebuild the index from the files (after a lost or damaged index.sqlite).
    pub fn rebuild(&mut self) -> Result<u64> {
        let mut n = 0;
        let root = self.root.clone();
        for home_id in read_dirs(&root)? {
            for camera in read_dirs(&root.join(&home_id))? {
                for y in read_dirs(&root.join(&home_id).join(&camera))? {
                    for m in read_dirs(&root.join(&home_id).join(&camera).join(&y))? {
                        for d in read_dirs(&root.join(&home_id).join(&camera).join(&y).join(&m))? {
                            let day = format!("{y}/{m}/{d}");
                            let dir = root.join(&home_id).join(&camera).join(&day);
                            for e in fs::read_dir(&dir)?.flatten() {
                                let name = e.file_name().to_string_lossy().into_owned();
                                let size = e.metadata().map_or(0, |m| m.len());
                                let Some(p) = Piece::parse_file_name(&home_id, &camera, &day, &name, size) else { continue };
                                if self.has(&p.hash)? {
                                    continue;
                                }
                                let bytes = if p.kind == Kind::Recording { fs::read(e.path())? } else { vec![] };
                                let rel = PathBuf::from(&home_id).join(&camera).join(&day).join(&name);
                                self.index(&p, &rel.to_string_lossy(), &bytes)?;
                                n += 1;
                            }
                        }
                    }
                }
            }
        }
        Ok(n)
    }
}

/// The file at the top of a home folder: which home it belongs to.
pub const HOME_FILE: &str = "homecam.json";

/// Claim a folder for home `home_id`: write its `homecam.json`, or check that the one there names
/// the same home (two homes in one folder would mix their recordings).
pub fn claim_folder(root: &Path, home_id: &str) -> Result<()> {
    let f = root.join(HOME_FILE);
    match fs::read(&f) {
        Ok(b) => {
            let v: serde_json::Value = serde_json::from_slice(&b).map_err(|e| Error::Corrupt(format!("{}: {e}", f.display())))?;
            match v["id"].as_str() {
                Some(id) if id == home_id => Ok(()),
                id => Err(Error::Corrupt(format!("{} belongs to home {:?}, not {home_id:?}", root.display(), id.unwrap_or("?")))),
            }
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            fs::create_dir_all(root)?;
            Ok(fs::write(f, serde_json::json!({ "id": home_id, "name": home_id }).to_string())?)
        }
        Err(e) => Err(e.into()),
    }
}

fn read_dirs(p: &Path) -> io::Result<Vec<String>> {
    let mut v: Vec<String> = fs::read_dir(p)?.flatten().filter(|e| e.path().is_dir()).map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    v.sort();
    Ok(v)
}

pub use platform::disk_space;

/// The free-space floor: the larger of 10% of the disk and 20 GB.
pub fn default_floor(total: u64) -> u64 {
    (total / 10).max(20 << 30)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("store-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        d
    }

    fn recording(id: &str, start: Ms, end: Ms, rev: u32, picture: Option<String>) -> Recording {
        Recording {
            id: id.into(),
            home_id: "home".into(),
            camera: "kitchen".into(),
            start,
            end,
            open: false,
            rev,
            kind: "motion".into(),
            peak_pct: 3.0,
            moving_frames: 9,
            boxes: vec![[0.1, 0.1, 0.3, 0.4]],
            picture,
            codec: Some("avc1.640028".into()),
            width: 1280,
            height: 720,
            video_end: None,
            recognition: None,
        }
    }

    #[test]
    fn a_record_is_filed_under_the_home_its_piece_was_let_into() {
        let mut s = Store::open(&tmp("record-home")).unwrap();
        let rec = serde_json::to_vec(&recording("p1000", 1000, 6000, 0, None)).unwrap();
        // the record inside says home/kitchen
        s.put(&Piece::new("beach", "porch", Kind::Recording, 1000, 6000, Some("p1000"), 0, &rec), &rec).unwrap();
        assert_eq!(s.recordings("home", "kitchen", 0, Ms::MAX).unwrap(), [] as [Recording; 0], "not into another home");
        let [p] = &s.recordings("beach", "porch", 0, Ms::MAX).unwrap()[..] else { panic!("one record") };
        assert_eq!((p.home_id.as_str(), p.camera.as_str(), p.start), ("beach", "porch", 1000));
    }

    fn put_recording(s: &mut Store, start: Ms, tag: u8) -> Vec<Piece> {
        let id = Recording::id_for(start);
        let mut out = vec![];
        let pic = vec![tag, 1, 2, 3];
        let pp = Piece::new("home", "kitchen", Kind::Picture, start + 1000, start + 1000, Some(&id), 0, &pic);
        s.put(&pp, &pic).unwrap();
        out.push(pp.clone());
        let init = vec![tag, 0];
        let ip = Piece::new("home", "kitchen", Kind::Init, start - 10_000, start - 10_000, Some(&id), 0, &init);
        s.put(&ip, &init).unwrap();
        out.push(ip);
        for i in 0..3u32 {
            let c = vec![tag, 9, i as u8];
            let cp = Piece::new("home", "kitchen", Kind::Chunk, start - 10_000 + Ms::from(i) * 2000, start - 8000 + Ms::from(i) * 2000, Some(&id), i + 1, &c);
            s.put(&cp, &c).unwrap();
            out.push(cp);
        }
        for rev in 0..2 {
            let rec = serde_json::to_vec(&recording(&id, start, start + 5000 + Ms::from(rev), rev, Some(pp.hash.clone()))).unwrap();
            let rp = Piece::new("home", "kitchen", Kind::Recording, start, start + 5000, Some(&id), rev, &rec);
            s.put(&rp, &rec).unwrap();
            out.push(rp);
        }
        out
    }

    #[test]
    fn a_rebuilt_recap_replaces_the_older() {
        let root = tmp("recap");
        let mut s = Store::open(&root).unwrap();
        let day = 1_796_871_600_000;
        let recap = |seq: u32, b: &[u8]| Piece::new("home", "kitchen", Kind::Recap, day, day + 86_400_000, None, seq, b);
        let (a, b) = (recap(1, b"first"), recap(2, b"second"));
        assert!(s.put(&a, b"first").unwrap());
        assert!(s.put(&b, b"second").unwrap());
        assert!(!s.put(&recap(1, b"late copy"), b"late copy").unwrap(), "an older build arriving late is ignored");
        let left = s.pieces("home", "kitchen", Kind::Recap, day, day + 1).unwrap();
        assert_eq!(left.iter().map(|p| p.seq).collect::<Vec<_>>(), vec![2]);
        assert_eq!(s.delete_recaps("home", "kitchen", Kind::Recap, day, day + 1).unwrap(), 6);
        assert_eq!(s.span("home", None, Kind::Recap).unwrap(), (None, None));
        for (i, t) in [day + 5, day + 1, day + 9].into_iter().enumerate() {
            let b = [i as u8];
            s.put(&Piece::new("home", if i == 2 { "hall" } else { "kitchen" }, Kind::Still, t, t, None, 0, &b), &b).unwrap();
        }
        assert_eq!(s.span("home", Some("kitchen"), Kind::Still).unwrap(), (Some(day + 1), Some(day + 5)));
        assert_eq!(s.span("home", None, Kind::Still).unwrap(), (Some(day + 1), Some(day + 9)));
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn video_end_drops_chunks_sent_too_soon() {
        let root = tmp("video");
        let mut s = Store::open(&root).unwrap();
        let t = 1_796_845_997_000;
        let id = Recording::id_for(t);
        let chunk = |i: u32| {
            let c = vec![7, i as u8];
            (Piece::new("home", "kitchen", Kind::Chunk, t + Ms::from(i) * 2000, t + Ms::from(i + 1) * 2000, Some(&id), i + 1, &c), c)
        };
        // an open record and 4 chunks, as a camera sends them while the recording lasts
        let mut rec = recording(&id, t, t, 0, None);
        rec.open = true;
        let put_rec = |s: &mut Store, rec: &Recording| {
            let b = serde_json::to_vec(rec).unwrap();
            s.put(&Piece::new("home", "kitchen", Kind::Recording, rec.start, rec.end, Some(&rec.id), rec.rev, &b), &b).unwrap();
        };
        put_rec(&mut s, &rec);
        for i in 0..4 {
            let (p, c) = chunk(i);
            s.put(&p, &c).unwrap();
        }
        // closed: the video ends 3 s in; chunks starting after that go, and late ones are refused
        (rec.open, rec.rev, rec.end, rec.video_end) = (false, 1, t + 1000, Some(t + 3000));
        put_rec(&mut s, &rec);
        let (late, c) = chunk(5);
        assert!(!s.put(&late, &c).unwrap());
        let video = s.recording_video("home", "kitchen", &id).unwrap();
        assert_eq!(video.iter().map(|p| p.seq).collect::<Vec<_>>(), vec![1, 2]);
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn put_query_forward_and_rebuild() {
        let root = tmp("basic");
        let mut s = Store::open(&root).unwrap();
        let t = 1_796_845_997_000;
        let pieces = put_recording(&mut s, t, 1);
        // duplicates and corrupt bytes
        assert!(!s.put(&pieces[0], &[1, 1, 2, 3]).unwrap());
        assert!(s.put(&pieces[1], b"other bytes").is_err());
        let ps = s.recordings("home", "kitchen", t - 1, t + 1).unwrap();
        assert_eq!(ps.len(), 1);
        assert_eq!(ps[0].rev, 1, "the newer record wins");
        assert_eq!(ps[0].end, t + 5001);
        let video = s.recording_video("home", "kitchen", &ps[0].id).unwrap();
        assert_eq!(video.iter().map(|p| (p.kind, p.seq)).collect::<Vec<_>>(), vec![(Kind::Init, 0), (Kind::Chunk, 1), (Kind::Chunk, 2), (Kind::Chunk, 3)]);
        assert_eq!(s.read(&video[2].hash).unwrap().unwrap(), vec![1, 9, 1]);
        // forwarding: records and pictures first
        let todo = s.unforwarded(100).unwrap();
        assert_eq!(todo.len(), 7);
        assert!(matches!(todo[0].kind, Kind::Recording | Kind::Picture));
        s.mark_forwarded(&todo[..3].iter().map(|p| p.hash.clone()).collect::<Vec<_>>()).unwrap();
        assert_eq!(s.unforwarded_count().unwrap(), 4);
        assert_eq!(s.missing(&[pieces[0].hash.clone(), "f".repeat(64)]).unwrap(), vec!["f".repeat(64)]);
        // lose the index, rebuild from the files
        drop(s);
        for f in ["index.sqlite", "index.sqlite-wal", "index.sqlite-shm"] {
            let _ = fs::remove_file(root.join(f));
        }
        let mut s = Store::open(&root).unwrap();
        assert_eq!(s.rebuild().unwrap(), 7);
        let ps = s.recordings("home", "kitchen", t - 1, t + 1).unwrap();
        assert_eq!((ps.len(), ps[0].rev), (1, 1));
        assert_eq!(s.recording_video("home", "kitchen", &ps[0].id).unwrap().len(), 4);
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn floor_deletes_video_before_pictures_and_owner_delete_is_local() {
        let root = tmp("floor");
        let mut s = Store::open(&root).unwrap();
        let (a, b) = (1_796_000_000_000, 1_796_100_000_000);
        put_recording(&mut s, a, 1);
        put_recording(&mut s, b, 2);
        // pretend each deleted piece frees one unit; we need 5 units, video alone has 8
        let before = s_count(&root);
        s.enforce_floor(5, || Ok(before - s_count(&root))).unwrap();
        let kinds: Vec<String> = {
            let mut st = s.db.prepare("SELECT kind FROM pieces ORDER BY t0").unwrap();
            st.query_map([], |r| r.get(0)).unwrap().map(|x| x.unwrap()).collect()
        };
        assert!(kinds.iter().filter(|k| *k == "picture" || *k == "recording").count() == 6, "{kinds:?}");
        assert_eq!(s.recordings("home", "kitchen", 0, Ms::MAX).unwrap().len(), 2);
        s.delete_recording("home", "kitchen", &Recording::id_for(b)).unwrap();
        assert_eq!(s.recordings("home", "kitchen", 0, Ms::MAX).unwrap().len(), 1);
        fs::remove_dir_all(&root).unwrap();
    }

    fn s_count(root: &Path) -> u64 {
        let c = Connection::open(root.join("index.sqlite")).unwrap();
        c.query_row("SELECT count(*) FROM pieces", [], |r| r.get::<_, i64>(0)).unwrap() as u64
    }

    #[test]
    fn a_home_folder_with_its_index_elsewhere() {
        let (root, index) = (tmp("folder"), tmp("folder-index").join("index.sqlite"));
        claim_folder(&root, "home").unwrap();
        claim_folder(&root, "home").unwrap();
        assert!(claim_folder(&root, "other").is_err(), "one home per folder");
        let mut s = Store::open_with(&root, Some(&index)).unwrap();
        assert!(!root.join("index.sqlite").exists() && index.exists(), "the index lives elsewhere");
        let p = Piece::new("home", "desk", Kind::Chunk, 1_796_845_997_250, 1_796_845_999_250, Some("p1"), 1, b"video");
        assert!(s.put(&p, b"video").unwrap());
        assert_eq!(s.read(&p.hash).unwrap().unwrap(), b"video");
        fs::remove_dir_all(&root).unwrap();
        fs::remove_dir_all(index.parent().unwrap()).unwrap();
    }

    #[test]
    fn a_held_piece_is_listed_without_bytes() {
        let root = tmp("held");
        let mut s = Store::open(&root).unwrap();
        let p = Piece { held: true, ..Piece::new("home", "camera", Kind::Chunk, 1000, 3000, Some("p1"), 1, b"on the camera") };
        assert!(s.put_held(&p).unwrap());
        assert!(!s.put_held(&p).unwrap());
        assert!(s.put_held(&Piece { kind: Kind::Picture, ..p.clone() }).is_err(), "only video stays on a camera");
        assert!(s.piece(&p.hash).unwrap().unwrap().held);
        assert_eq!(s.oldest_stored_video("home").unwrap(), None, "a held entry is not video this store holds");
        assert_eq!(s.read(&p.hash).unwrap(), None);
        assert_eq!(s.recording_video("home", "camera", "p1").unwrap().len(), 1);
        assert_eq!(s.delete_video("home", "camera", i64::MAX, false, false).unwrap(), 0);
        assert!(s.has(&p.hash).unwrap(), "stored-video deletes leave held entries");
        s.delete_recording("home", "camera", "p1").unwrap();
        assert!(!s.has(&p.hash).unwrap());
    }
}
