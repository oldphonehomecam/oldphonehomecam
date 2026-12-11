//! The kitchen camera (homecamd's own capture) writing into the piece store like a browser
//! camera would: for each period, a record, its picture and its clip (pre-roll to post-roll, cut
//! from the recording by stream copy and split into 2-second fragments); between periods, one
//! still a minute. Also enforces the store's disk floor.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use detect::Closed;
use proto::{Between, CameraSettings, Kind, Ms, Period, Piece};
use store::clock::{name_time, utc_ms};
use store::db::{default_floor, disk_space, Store};

use crate::analysis::At;
use crate::image;

pub struct Sink {
    store: Store,
    site: String,
    camera: String,
    recordings: PathBuf,
    settings: CameraSettings,
    last_still: f64,
    last_floor: Option<Instant>,
    last_beat: Option<Instant>,
}

type Error = Box<dyn std::error::Error + Send + Sync>;

/// The kv key where a recorder on the agent's machine writes the time, once a minute: the agent
/// shows such a camera online while it is fresh (browser cameras: while connected).
pub fn heartbeat_key(site: &str, camera: &str) -> String {
    format!("heartbeat:{site}/{camera}")
}

impl Sink {
    pub fn open(root: &Path, site: &str, camera: &str, label: &str, recordings: &Path) -> Result<Sink, Error> {
        let mut store = Store::open(root)?;
        let settings = match store.camera(site, camera)? {
            Some(c) => c.settings,
            None => store.upsert_camera(site, camera, label, None, None)?.settings,
        };
        Ok(Sink { store, site: site.into(), camera: camera.into(), recordings: recordings.into(), settings, last_still: f64::MIN, last_floor: None, last_beat: None })
    }

    fn put(&mut self, kind: Kind, t0: Ms, t1: Ms, period: Option<&str>, seq: u32, bytes: &[u8]) -> Result<Piece, Error> {
        let p = Piece::new(&self.site, &self.camera, kind, t0, t1, period, seq, bytes);
        self.store.put(&p, bytes)?;
        Ok(p)
    }

    /// Every analysis frame: a still when due, and the disk floor once an hour.
    pub fn tick(&mut self, jpeg: &[u8], t: f64) {
        if self.last_beat.is_none_or(|l| l.elapsed() > Duration::from_secs(60)) {
            self.last_beat = Some(Instant::now());
            self.heartbeat();
        }
        if let Between::Pictures { every_s } = self.settings.between {
            if t - self.last_still >= every_s as f64 {
                self.last_still = t;
                let still = image::recompress(jpeg, 70).map_err(|e| e.to_string()).and_then(|b| {
                    let ms = utc_ms(t);
                    self.put(Kind::Still, ms, ms, None, 0, &b).map_err(|e| e.to_string())
                });
                if let Err(e) = still {
                    eprintln!("homecamd: still not stored: {e}");
                }
            }
        }
        if self.last_floor.is_none_or(|l| l.elapsed() > Duration::from_secs(3600)) {
            self.last_floor = Some(Instant::now());
            keep_floor(&mut self.store);
        }
    }

    /// Mark the camera as seen, write its [`heartbeat_key`] (the agent shows it online), and pick
    /// up settings the owner changed.
    fn heartbeat(&mut self) {
        let now = crate::now_ms();
        let r = self.store.camera(&self.site, &self.camera).and_then(|c| {
            let name = c.map(|c| c.name).unwrap_or(self.camera.clone());
            self.store.set(&heartbeat_key(&self.site, &self.camera), &now.to_string())?;
            self.store.upsert_camera(&self.site, &self.camera, &name, None, Some(now))
        });
        match r {
            Ok(c) => self.settings = c.settings,
            Err(e) => eprintln!("homecamd: camera record: {e}"),
        }
    }

    /// A closed period: record, picture and clip.
    pub fn period(&mut self, closed: &Closed<At>) -> Result<(), Error> {
        let (Closed::Motion(p) | Closed::Light(p)) = closed;
        let mut rec = Period::from_closed(&self.site, &self.camera, closed, utc_ms);
        let (id, start, end) = (rec.id.clone(), rec.start, rec.end);
        if let (Closed::Motion(_), Some(peak)) = (closed, &p.peak) {
            let at = utc_ms(peak.at.1);
            rec.picture = Some(self.put(Kind::Picture, at, at, Some(&id), 0, &peak.at.0)?.hash);
            let (pre, post) = (self.settings.pre_roll_s as f64, self.settings.post_roll_s as f64);
            match clip(&self.recordings, p.start - pre, p.end + post) {
                Ok(parts) => {
                    // each segment's timeline starts at zero: later ones move onto the first's,
                    // so a period across a segment boundary plays as one clip
                    let (mut seq, mut end_us, mut last_init) = (0, None::<i64>, None::<Vec<u8>>);
                    for part in parts {
                        let s = &part.split;
                        let Some(first) = s.fragments.first() else { continue };
                        if let Some(t) = &s.track {
                            (rec.codec, rec.width, rec.height) = (Some(t.codec_string()), t.width as u32, t.height as u32);
                        }
                        let base = utc_ms(part.segment_start);
                        if last_init.as_ref() != Some(&s.init) {
                            let t0 = base + first.start / 1000;
                            self.put(Kind::Init, t0, t0, Some(&id), seq, &media::tag_init(&s.init, &id))?;
                            seq += 1;
                            last_init = Some(s.init.clone());
                        }
                        // continue exactly where the previous part ended (µs, then track ticks)
                        let shift_us = end_us.map(|e| (e - first.start).max(0)).unwrap_or(0);
                        let shift = (shift_us as i128 * s.timescale as i128 / 1_000_000) as u64;
                        if let Some(last) = s.fragments.last() {
                            end_us = Some(shift_us + last.start + last.duration);
                        }
                        for f in &s.fragments {
                            let t0 = base + f.start / 1000;
                            let bytes = if shift > 0 { media::rebase(&f.bytes, shift) } else { f.bytes.clone() };
                            self.put(Kind::Chunk, t0, t0 + f.duration / 1000, Some(&id), seq, &bytes)?;
                            seq += 1;
                        }
                    }
                }
                Err(e) => eprintln!("homecamd: clip for {id} not cut: {e}"),
            }
        }
        let json = serde_json::to_vec(&rec)?;
        self.put(Kind::Period, start, end, Some(&id), rec.rev, &json)?;
        Ok(())
    }
}

/// The part of one recording segment that a clip needs, keeping the segment's own timeline.
struct Part {
    segment_start: f64,
    split: media::Split,
}

/// The recordings between local times `a` and `b`, one part per segment they span, in whole
/// fragments (each starts with a keyframe, so the first one may begin up to a keyframe interval
/// before `a`). A segment still being written (`.live.mp4`) is already fragmented and is split
/// as is; a finished one is remuxed to fragments by stream copy first.
fn clip(dir: &Path, a: f64, b: f64) -> Result<Vec<Part>, Error> {
    let mut segments: Vec<(f64, String)> = fs::read_dir(dir)?
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            let t = name.ends_with(".mp4").then(|| name_time(&name)).flatten()?;
            Some((t, name))
        })
        .collect();
    // a segment that was just remuxed exists as both; the final .mp4 wins
    segments.sort_by(|x, y| x.0.total_cmp(&y.0).then(x.1.contains(".live.").cmp(&y.1.contains(".live."))));
    segments.dedup_by(|x, y| x.0 == y.0);
    let first = segments.iter().rposition(|(t, _)| *t <= a).unwrap_or(0);
    let mut parts = vec![];
    for (start, name) in segments.iter().skip(first) {
        if *start >= b {
            break;
        }
        let path = dir.join(name);
        let mp4 = if name.contains(".live.") {
            fs::read(&path)?
        } else {
            Command::new(std::env::var("FFMPEG").unwrap_or("ffmpeg".into()))
                .args(["-v", "error", "-nostdin", "-i"])
                .arg(&path)
                .args(["-map", "0:v:0", "-c", "copy", "-movflags", "frag_keyframe+empty_moov+default_base_moof", "-f", "mp4", "pipe:1"])
                .stdin(Stdio::null())
                .stderr(Stdio::null())
                .output()?
                .stdout
        };
        let Ok(mut split) = media::split(&mp4) else { continue };
        let (from, to) = (((a - start) * 1e6) as i64, ((b - start) * 1e6) as i64);
        split.fragments.retain(|f| f.start + f.duration > from && f.start < to);
        // start on a keyframe
        while split.fragments.first().is_some_and(|f| !f.key) {
            split.fragments.remove(0);
        }
        if !split.fragments.is_empty() {
            parts.push(Part { segment_start: *start, split });
        }
    }
    if parts.is_empty() {
        return Err(format!("no recording covers {a:.0}-{b:.0}").into());
    }
    Ok(parts)
}

/// The disk floor once an hour, off the async threads (`store` picks the store out of `owner`).
pub fn floor_hourly<T: Send + Sync + 'static>(owner: std::sync::Arc<T>, store: fn(&T) -> &std::sync::Mutex<Store>) {
    tokio::spawn(async move {
        loop {
            let o = owner.clone();
            let _ = tokio::task::spawn_blocking(move || keep_floor(&mut store(&o).lock().expect("store lock"))).await;
            tokio::time::sleep(Duration::from_secs(3600)).await;
        }
    });
}

/// The store's disk, for the health page: its size, free space, floor, and oldest video kept.
pub fn disk(store: &Store, site: &str) -> proto::Disk {
    let (free, total) = disk_space(store.root()).unwrap_or_default();
    proto::Disk { total, free, floor: default_floor(total), oldest_video: store.span(site, None, proto::Kind::Chunk).ok().and_then(|s| s.0) }
}

/// Keep the store's disk above its floor: delete the oldest recordings if it is below.
pub fn keep_floor(store: &mut Store) {
    let root = store.root().to_path_buf();
    let floor = disk_space(&root).map(|(_, total)| default_floor(total));
    match floor.map_err(store::db::Error::from).and_then(|f| store.enforce_floor(f, || disk_space(&root).map(|(free, _)| free))) {
        Ok(0) => {}
        Ok(n) => eprintln!("homecamd: disk floor: deleted {} MB of the oldest recordings", n >> 20),
        Err(e) => eprintln!("homecamd: disk floor: {e}"),
    }
}
