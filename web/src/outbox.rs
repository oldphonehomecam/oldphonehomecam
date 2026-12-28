//! The camera's outbox in the Origin Private File System: pieces wait here until the home computer
//! acknowledges them, so nothing is lost while the home computer is unreachable.
//!
//! Layout, under `outbox/<home_id>/<camera>/`:
//! - `ready/<name>`: between-recording pieces (stills, light records), ready to send;
//! - `p/<recording>/<name>`: a recording's pieces; written while it is open, ready once its record is
//!   there (a recording that turns out to be nothing is deleted);
//! - `kept/<name>`: sent videos kept for the home when it keeps video on the camera, which the
//!   home computer asks for when someone watches, until the cap, the days limit or the browser's quota.
//!
//! `<name>` is `<t0>_<t1>_<kind>_<recording|->_<seq>_<hash>`.

use domain::{Kind, Piece};
use js_sys::{AsyncIterator, Reflect};
use wasm_bindgen::JsCast;
use wasm_bindgen::JsValue;
use web_sys::{FileSystemDirectoryHandle, FileSystemFileHandle, FileSystemGetDirectoryOptions, FileSystemGetFileOptions, FileSystemRemoveOptions, FileSystemWritableFileStream};

use crate::util::{self, Res, msg, wait, wait_any};

/// Most bytes the outbox keeps; past it, the oldest stills go first, then the oldest recordings.
pub const CAP: u64 = 2 << 30;

#[derive(Clone)]
pub struct Outbox {
    dir: FileSystemDirectoryHandle,
    home_id: String,
    camera: String,
}

/// A stored piece and where it is.
#[derive(Clone, Debug)]
pub struct Entry {
    pub piece: Piece,
    /// the recording folder, or `None` for `ready/`
    pub folder: Option<String>,
}

impl recorder::upload::Pending for Entry {
    fn piece(&self) -> &Piece {
        &self.piece
    }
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

async fn subdir(d: &FileSystemDirectoryHandle, name: &str) -> Res<FileSystemDirectoryHandle> {
    let o = FileSystemGetDirectoryOptions::new();
    o.set_create(true);
    wait(d.get_directory_handle_with_options(name, &o)).await
}

/// (name, handle) of every entry in a folder.
async fn entries(d: &FileSystemDirectoryHandle) -> Res<Vec<(String, JsValue)>> {
    let it: AsyncIterator = d.entries();
    let mut out = vec![];
    loop {
        let r = wait_any(it.next().map_err(msg)?).await?;
        if Reflect::get(&r, &"done".into()).map_or(true, |v| v.is_truthy()) {
            return Ok(out);
        }
        let pair: js_sys::Array = Reflect::get(&r, &"value".into()).map_err(msg)?.unchecked_into();
        out.push((pair.get(0).as_string().unwrap_or_default(), pair.get(1)));
    }
}

/// (bytes used, bytes granted) by the browser for this home; (0, MAX) if it won't say.
async fn storage_estimate() -> (u64, u64) {
    let Ok(promise) = util::window().navigator().storage().estimate() else { return (0, u64::MAX) };
    let Ok(e) = wait_any(promise).await else { return (0, u64::MAX) };
    let field = |k: &str| Reflect::get(&e, &k.into()).ok().and_then(|v| v.as_f64()).map(|v| v as u64);
    (field("usage").unwrap_or(0), field("quota").unwrap_or(u64::MAX))
}

async fn file_size(h: &JsValue) -> u64 {
    let h: &FileSystemFileHandle = h.unchecked_ref();
    match wait::<web_sys::File>(h.get_file()).await {
        Ok(f) => f.size() as u64,
        Err(_) => 0,
    }
}

impl Outbox {
    pub async fn open(home_id: &str, camera: &str) -> Res<Self> {
        let storage = util::window().navigator().storage();
        let root: FileSystemDirectoryHandle = wait(storage.get_directory()).await?;
        let mut dir = subdir(&root, "outbox").await?;
        for part in [home_id, camera] {
            dir = subdir(&dir, part).await?;
        }
        Ok(Self { dir, home_id: home_id.into(), camera: camera.into() })
    }

    async fn folder(&self, folder: Option<&str>) -> Res<FileSystemDirectoryHandle> {
        match folder {
            None => subdir(&self.dir, "ready").await,
            Some(p) => subdir(&subdir(&self.dir, "p").await?, p).await,
        }
    }

    /// Store a piece, ready to send.
    pub async fn put(&self, p: &Piece, bytes: &[u8]) -> Res<()> {
        let d = self.folder(None).await?;
        let o = FileSystemGetFileOptions::new();
        o.set_create(true);
        let f: FileSystemFileHandle = wait(d.get_file_handle_with_options(&name(p), &o)).await?;
        let w: FileSystemWritableFileStream = wait(f.create_writable()).await?;
        wait_any(w.write_with_u8_array(bytes).map_err(msg)?).await?;
        wait_any(w.close()).await?;
        Ok(())
    }

    pub async fn read(&self, e: &Entry) -> Res<Vec<u8>> {
        let d = self.folder(e.folder.as_deref()).await?;
        let f: FileSystemFileHandle = wait(d.get_file_handle(&name(&e.piece))).await?;
        let file: web_sys::File = wait(f.get_file()).await?;
        Ok(util::bytes(&wait_any(file.array_buffer()).await?))
    }

    pub async fn remove(&self, e: &Entry) -> Res<()> {
        let d = self.folder(e.folder.as_deref()).await?;
        wait_any(d.remove_entry(&name(&e.piece))).await?;
        if let Some(p) = &e.folder {
            // the last piece of a recording takes its folder with it
            if entries(&d).await?.is_empty() {
                self.drop_recording(p).await?;
            }
        }
        Ok(())
    }

    /// Delete a recording's folder and everything in it.
    pub async fn drop_recording(&self, recording: &str) -> Res<()> {
        let o = FileSystemRemoveOptions::new();
        o.set_recursive(true);
        let p = subdir(&self.dir, "p").await?;
        wait_any(p.remove_entry_with_options(recording, &o)).await.map(|_| ())
    }

    /// A sent video, kept for the home: moved out of the way of sending.
    pub async fn keep(&self, e: &Entry) -> Res<()> {
        let bytes = self.read(e).await?;
        let kept = subdir(&self.dir, "kept").await?;
        let o = FileSystemGetFileOptions::new();
        o.set_create(true);
        let f: FileSystemFileHandle = wait(kept.get_file_handle_with_options(&name(&e.piece), &o)).await?;
        let w: FileSystemWritableFileStream = wait(f.create_writable()).await?;
        wait_any(w.write_with_u8_array(&bytes).map_err(msg)?).await?;
        wait_any(w.close()).await?;
        self.remove(e).await
    }

    /// Kept videos, oldest first: (piece, its file name).
    async fn kept_list(&self) -> Res<Vec<(Piece, String)>> {
        let mut list = vec![];
        for (n, h) in entries(&subdir(&self.dir, "kept").await?).await? {
            let size = file_size(&h).await;
            if let Some(p) = parse(&self.home_id, &self.camera, &n, size) {
                list.push((p, n));
            }
        }
        list.sort_by_key(|(p, _)| (p.t0, p.seq));
        Ok(list)
    }

    /// A kept video's bytes, by hash.
    pub async fn kept(&self, hash: &str) -> Option<Vec<u8>> {
        let (_, n) = self.kept_list().await.ok()?.into_iter().find(|(p, _)| p.hash == hash)?;
        let kept = subdir(&self.dir, "kept").await.ok()?;
        let f: FileSystemFileHandle = wait(kept.get_file_handle(&n)).await.ok()?;
        let file: web_sys::File = wait(f.get_file()).await.ok()?;
        Some(util::bytes(&wait_any(file.array_buffer()).await.ok()?))
    }

    /// Delete kept videos, oldest first, past `gb`, older than `days` (0: no limit), or while
    /// this home uses more than 80% of what the browser grants it.
    pub async fn prune_kept(&self, gb: u32, days: u32, now: domain::Ms) -> Res<()> {
        let list = self.kept_list().await?;
        let mut total: u64 = list.iter().map(|(p, _)| p.size).sum();
        let (mut usage, quota) = storage_estimate().await;
        let kept = subdir(&self.dir, "kept").await?;
        for (p, n) in list {
            let old = days > 0 && p.t0 < now - i64::from(days) * 86_400_000;
            if !(old || total > u64::from(gb) << 30 || usage > quota / 10 * 8) {
                break;
            }
            wait_any(kept.remove_entry(&n)).await?;
            total -= p.size;
            usage = usage.saturating_sub(p.size);
        }
        Ok(())
    }

    /// The owner deleted a recording: whatever of it is waiting or kept goes.
    pub async fn forget(&self, recording: &str) -> Res<()> {
        let (ready, _) = self.ready().await?;
        for e in ready.iter().filter(|e| e.piece.recording.as_deref() == Some(recording)) {
            self.remove(e).await?;
        }
        let kept = subdir(&self.dir, "kept").await?;
        for (p, n) in self.kept_list().await? {
            if p.recording.as_deref() == Some(recording) {
                wait_any(kept.remove_entry(&n)).await?;
            }
        }
        Ok(())
    }

    /// Pieces to send, oldest first, and the outbox's size. Over [`CAP`], the oldest go first.
    /// (Recording folders are from an earlier version, which held a recording back until it closed:
    /// whatever is in them is sent too.)
    pub async fn ready(&self) -> Res<(Vec<Entry>, u64)> {
        let mut out = vec![];
        let mut total = 0u64;
        let mut stills: Vec<(Entry, u64)> = vec![];
        for (n, h) in entries(&self.folder(None).await?).await? {
            let size = file_size(&h).await;
            total += size;
            if let Some(piece) = parse(&self.home_id, &self.camera, &n, size) {
                stills.push((Entry { piece, folder: None }, size));
            }
        }
        let mut recordings: Vec<(String, Vec<Entry>, u64)> = vec![];
        for (pname, h) in entries(&subdir(&self.dir, "p").await?).await? {
            let d: FileSystemDirectoryHandle = h.unchecked_into();
            let (mut list, mut size) = (vec![], 0u64);
            for (n, fh) in entries(&d).await? {
                let s = file_size(&fh).await;
                size += s;
                if let Some(piece) = parse(&self.home_id, &self.camera, &n, s) {
                    list.push(Entry { piece, folder: Some(pname.clone()) });
                }
            }
            total += size;
            recordings.push((pname, list, size));
        }
        stills.sort_by_key(|(e, _)| e.piece.t0);
        recordings.sort_by(|a, b| a.0.cmp(&b.0));
        while total > CAP && !stills.is_empty() {
            let (e, s) = stills.remove(0);
            self.remove(&e).await?;
            total -= s;
        }
        while total > CAP && !recordings.is_empty() {
            let (p, _, s) = recordings.remove(0);
            self.drop_recording(&p).await?;
            total -= s;
        }
        out.extend(stills.into_iter().map(|(e, _)| e));
        for (_, mut list, _) in recordings {
            // the record last: the home computer shows a recording once its record arrives
            list.sort_by_key(|e| (e.piece.kind == Kind::Recording, e.piece.seq));
            out.extend(list);
        }
        Ok((out, total))
    }
}
