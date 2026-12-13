//! A home folder this browser writes itself, with no agent: a folder on this computer or a LAN
//! share mapped as a drive, picked once (File System Access API: Chrome and Edge on desktop).
//!
//! The layout is every store's (docs/ARCHITECTURE.md, The big picture):
//! `<folder>/<site>/<camera>/YYYY/MM/DD/<piece file name>` (UTC), `homecam.json` at the top
//! (the home's id and name), `camera.json` in each camera's folder (its name). An agent pointed
//! at the same folder takes the files in.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};

use js_sys::{Function, Object, Reflect};
use proto::{Ms, Piece};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{FileSystemDirectoryHandle, FileSystemRemoveOptions};

use crate::key;
use crate::outbox::{entries, file_size, read_file, subdir, write_file};
use crate::util::{self, msg, wait, wait_any, Res};

/// Without an agent each camera keeps its folder under these: days, and GB.
pub const DAYS: u32 = 30;
pub const GB: u32 = 20;

#[derive(Clone)]
pub struct Folder {
    dir: FileSystemDirectoryHandle,
    pub site: String,
    pub name: String,
}

/// This browser can pick a folder.
pub fn supported() -> bool {
    Reflect::has(&util::window(), &"showDirectoryPicker".into()).unwrap_or(false)
}

/// Ask for a folder (needs a click), and remember it.
pub async fn pick() -> Res<FileSystemDirectoryHandle> {
    let f: Function = util::get(&util::window(), "showDirectoryPicker").dyn_into().map_err(|_| "this browser cannot pick a folder")?;
    let opts = Object::new();
    util::set(&opts, "id", "homecam");
    util::set(&opts, "mode", "readwrite");
    let dir: FileSystemDirectoryHandle = wait(f.call1(&util::window(), &opts).map_err(msg)?).await?;
    key::keep("folder", &dir).await?;
    Ok(dir)
}

/// The folder picked before, if any.
pub async fn saved() -> Option<FileSystemDirectoryHandle> {
    key::kept("folder").await.ok().flatten().map(JsCast::unchecked_into)
}

/// Forget the folder picked before.
pub async fn forget() {
    let _ = key::keep("folder", &JsValue::UNDEFINED).await;
}

/// Whether the page may write the folder; with `ask` (needs a click) the browser asks.
pub async fn allowed(dir: &FileSystemDirectoryHandle, ask: bool) -> bool {
    let opts = Object::new();
    util::set(&opts, "mode", "readwrite");
    let call = |name: &str| util::get(dir, name).dyn_into::<Function>().ok()?.call1(dir, &opts).ok();
    let Some(p) = call(if ask { "requestPermission" } else { "queryPermission" }) else { return false };
    wait_any(p).await.ok().and_then(|s| s.as_string()).as_deref() == Some("granted")
}

async fn read_json(dir: &FileSystemDirectoryHandle, name: &str) -> Option<serde_json::Value> {
    serde_json::from_slice(&read_file(dir, name).await.ok()?).ok()
}

async fn subdirs(dir: &FileSystemDirectoryHandle) -> Res<Vec<(String, FileSystemDirectoryHandle)>> {
    let mut v: Vec<_> = entries(dir).await?.into_iter().filter(|(_, h)| util::get(h, "kind").as_string().as_deref() == Some("directory")).map(|(n, h)| (n, h.unchecked_into())).collect();
    v.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(v)
}

impl Folder {
    /// The home of this folder (`homecam.json`), made on first use.
    pub async fn open(dir: FileSystemDirectoryHandle) -> Res<Folder> {
        let name = dir.name();
        let (site, name) = match read_json(&dir, "homecam.json").await {
            Some(h) => (h["id"].as_str().ok_or("homecam.json has no id")?.to_string(), h["name"].as_str().unwrap_or(&name).to_string()),
            None => {
                let site = format!("home-{}", util::random_id(6));
                write_file(&dir, "homecam.json", serde_json::json!({ "id": site, "name": name }).to_string().as_bytes()).await?;
                (site, name)
            }
        };
        Ok(Folder { dir, site, name })
    }

    async fn camera_dir(&self, camera: &str) -> Res<FileSystemDirectoryHandle> {
        subdir(&subdir(&self.dir, &self.site).await?, camera).await
    }

    /// Write `camera.json`: the name the viewer and the agent show.
    pub async fn name_camera(&self, camera: &str, name: &str) -> Res<()> {
        write_file(&self.camera_dir(camera).await?, "camera.json", serde_json::json!({ "name": name }).to_string().as_bytes()).await
    }

    pub async fn put(&self, p: &Piece, bytes: &[u8]) -> Res<()> {
        let mut d = self.camera_dir(&p.camera).await?;
        for part in p.day_path().split('/') {
            d = subdir(&d, part).await?;
        }
        write_file(&d, &p.file_name(), bytes).await
    }

    /// Keep a camera's folder under `days` and `gb`: whole days go, oldest first, never today.
    pub async fn prune(&self, camera: &str, days: u32, gb: u32, now: Ms) -> Res<()> {
        let (y, m, d, ..) = proto::utc(now - days as i64 * 86_400_000);
        let cutoff = format!("{y:04}/{m:02}/{d:02}");
        // (day, month folder, size)
        let mut list = vec![];
        for (y, yd) in subdirs(&self.camera_dir(camera).await?).await? {
            for (m, md) in subdirs(&yd).await? {
                for (d, dd) in subdirs(&md).await? {
                    let mut size = 0;
                    for (_, h) in entries(&dd).await? {
                        size += file_size(&h).await;
                    }
                    list.push((format!("{y}/{m}/{d}"), md.clone(), d, size));
                }
            }
        }
        let mut total: u64 = list.iter().map(|x| x.3).sum();
        list.pop();
        let o = FileSystemRemoveOptions::new();
        o.set_recursive(true);
        for (day, month, d, size) in list {
            if day >= cutoff && total <= (gb as u64) << 30 {
                break;
            }
            wait_any(month.remove_entry_with_options(&d, &o)).await?;
            total -= size;
        }
        Ok(())
    }
}

const DAY: Ms = 86_400_000;

/// A home folder read by a viewer, with no agent: it answers the queries an agent answers, from
/// the file names (and the period records' JSON).
pub struct Reader {
    pub folder: Folder,
    /// day folder `<camera>/YYYY/MM/DD` -> its pieces; past days are listed once, the last two
    /// again on every look (cameras are still writing them)
    days: RefCell<HashMap<String, Vec<Piece>>>,
    /// hash -> its day folder and file name
    homes: RefCell<HashMap<String, (FileSystemDirectoryHandle, String)>>,
    /// period records by hash (a file never changes)
    records: RefCell<HashMap<String, proto::Period>>,
}

async fn child(dir: &FileSystemDirectoryHandle, name: &str) -> Option<FileSystemDirectoryHandle> {
    wait(dir.get_directory_handle(name)).await.ok()
}

impl Reader {
    pub fn new(folder: Folder) -> Reader {
        Reader { folder, days: Default::default(), homes: Default::default(), records: Default::default() }
    }

    async fn day_dir(&self, camera: &str, day: &str) -> Option<FileSystemDirectoryHandle> {
        let mut d = child(&child(&self.folder.dir, &self.folder.site).await?, camera).await?;
        for part in day.split('/') {
            d = child(&d, part).await?;
        }
        Some(d)
    }

    /// The pieces of a camera's UTC day holding `t`.
    async fn day(&self, camera: &str, t: Ms) -> Vec<Piece> {
        let (y, m, d, ..) = proto::utc(t);
        let day = format!("{y:04}/{m:02}/{d:02}");
        let key = format!("{camera}/{day}");
        if t < util::now_ms() - 2 * DAY {
            if let Some(v) = self.days.borrow().get(&key) {
                return v.clone();
            }
        }
        let mut list = vec![];
        if let Some(dir) = self.day_dir(camera, &day).await {
            for (name, h) in entries(&dir).await.unwrap_or_default() {
                let Some(p) = Piece::parse_file_name(&self.folder.site, camera, &day, &name, file_size(&h).await) else { continue };
                self.homes.borrow_mut().insert(p.hash.clone(), (dir.clone(), name));
                list.push(p);
            }
        }
        list.sort_by_key(|p| (p.t0, p.seq));
        self.days.borrow_mut().insert(key, list.clone());
        list
    }

    /// A camera's pieces of these kinds (all if none) in the days around `from..to`.
    async fn around(&self, camera: &str, from: Ms, to: Ms, kinds: &[proto::Kind]) -> Vec<Piece> {
        let mut out = vec![];
        let mut t = from - DAY;
        while t < to + DAY {
            out.extend(self.day(camera, t).await.into_iter().filter(|p| kinds.is_empty() || kinds.contains(&p.kind)));
            t += DAY;
        }
        out
    }

    pub async fn fetch(&self, hash: &str) -> Res<Vec<u8>> {
        let (dir, name) = self.homes.borrow().get(hash).cloned().ok_or("not in the folder")?;
        read_file(&dir, &name).await
    }

    async fn record(&self, p: &Piece) -> Option<proto::Period> {
        if let Some(r) = self.records.borrow().get(&p.hash) {
            return Some(r.clone());
        }
        let r: proto::Period = serde_json::from_slice(&self.fetch(&p.hash).await.ok()?).ok()?;
        self.records.borrow_mut().insert(p.hash.clone(), r.clone());
        Some(r)
    }

    /// The latest record of each period overlapping `from..to`, oldest first.
    async fn periods(&self, camera: &str, from: Ms, to: Ms) -> Vec<proto::Period> {
        let mut latest: BTreeMap<String, proto::Period> = BTreeMap::new();
        for p in self.around(camera, from, to, &[proto::Kind::Period]).await {
            if let Some(r) = self.record(&p).await {
                if latest.get(&r.id).is_none_or(|o| r.rev >= o.rev) {
                    latest.insert(r.id.clone(), r);
                }
            }
        }
        let mut v: Vec<_> = latest.into_values().filter(|r| r.start < to && r.end >= from).collect();
        v.sort_by_key(|r| r.start);
        v
    }

    async fn cameras(&self) -> Vec<proto::Camera> {
        let Some(site) = child(&self.folder.dir, &self.folder.site).await else { return vec![] };
        let mut out = vec![];
        for (id, dir) in subdirs(&site).await.unwrap_or_default() {
            let name = read_json(&dir, "camera.json").await.and_then(|v| v["name"].as_str().map(String::from));
            // when it last wrote: the newest file of its newest day
            let mut seen = 0;
            if let Some((y, yd)) = subdirs(&dir).await.ok().and_then(|mut v| v.pop()) {
                if let Some((m, md)) = subdirs(&yd).await.ok().and_then(|mut v| v.pop()) {
                    if let Some((d, dd)) = subdirs(&md).await.ok().and_then(|mut v| v.pop()) {
                        let day = format!("{y}/{m}/{d}");
                        seen = entries(&dd).await.unwrap_or_default().iter().filter_map(|(n, _)| Piece::parse_file_name(&self.folder.site, &id, &day, n, 0)).map(|p| p.t1).max().unwrap_or(0);
                    }
                }
            }
            out.push(proto::Camera { name: name.unwrap_or_else(|| id.clone()), id, settings: Default::default(), seen, online: false, pending: false });
        }
        out
    }

    pub async fn query(&self, q: proto::Query) -> Res<serde_json::Value> {
        use proto::{Kind, Query};
        let json = |v: Result<serde_json::Value, serde_json::Error>| v.map_err(|e| e.to_string());
        let in_range = |from: Ms, to: Ms| move |p: &Piece| p.t0 >= from && p.t0 < to;
        match q {
            Query::Sites => {
                let site = proto::SiteInfo { id: self.folder.site.clone(), name: self.folder.name.clone(), tz: String::new(), cameras: self.cameras().await, codecs: vec![], keep: Default::default(), server: false };
                json(serde_json::to_value(vec![site]))
            }
            Query::Periods { camera, from, to, .. } => json(serde_json::to_value(self.periods(&camera, from, to).await)),
            Query::Stills { camera, from, to, .. } => json(serde_json::to_value(self.around(&camera, from, to, &[Kind::Still]).await.into_iter().filter(in_range(from, to)).collect::<Vec<_>>())),
            Query::Recaps { camera, from, to, .. } => json(serde_json::to_value(self.around(&camera, from, to, &[Kind::Recap, Kind::RecapVideo]).await.into_iter().filter(in_range(from, to)).collect::<Vec<_>>())),
            Query::PeriodPieces { camera, period, .. } => {
                let start: Ms = period.trim_start_matches('p').parse().map_err(|_| "not a period id")?;
                let mut v: Vec<Piece> = self.around(&camera, start, start, &[Kind::Init, Kind::Chunk]).await.into_iter().filter(|p| p.period.as_deref() == Some(period.as_str())).collect();
                v.sort_by_key(|p| (p.seq, p.kind == Kind::Chunk, p.t0));
                json(serde_json::to_value(v))
            }
            Query::Health { .. } | Query::Fetch { .. } => Err("needs the agent".into()),
        }
    }

    /// Delete a period's files: its video, records and picture.
    pub async fn delete_period(&self, camera: &str, period: &str) -> Res<()> {
        let start: Ms = period.trim_start_matches('p').parse().map_err(|_| "not a period id")?;
        let pictures: Vec<String> = self.periods(camera, start, start + 1).await.into_iter().filter(|r| r.id == period).filter_map(|r| r.picture).collect();
        let doomed: Vec<Piece> = self.around(camera, start, start, &[]).await.into_iter().filter(|p| p.period.as_deref() == Some(period) || pictures.contains(&p.hash)).collect();
        for p in doomed {
            let home = self.homes.borrow().get(&p.hash).cloned();
            if let Some((dir, name)) = home {
                wait_any(dir.remove_entry(&name)).await?;
            }
        }
        self.days.borrow_mut().retain(|k, _| !k.starts_with(&format!("{camera}/")));
        Ok(())
    }
}
