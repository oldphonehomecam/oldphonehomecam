//! Reads what a recap needs from the store into files.

use std::fs;
use std::path::Path;

use domain::{Kind, Ms, Piece, Recording};
use shared::Error;
use storage::Store;

use crate::actions::recaps::footage::{bytes, moving, video_bytes};
use crate::models::recaps::day::Day;
use crate::models::recaps::scenes::{Moment, Tile};
use crate::services::recaps::crop::crop;
use crate::services::recaps::pick::{pick, spread};

pub(crate) const MAX_TILES: usize = 9;

pub(crate) const MAX_VIDEOS: usize = 5;

/// stills in a quiet day's time-lapse (15 fps for 10 s)
pub(crate) const MAX_STILLS: usize = 150;

/// What a recap is drawn from: the files are in its folder.
pub(crate) struct Gathered {
    /// the day's recordings with movement
    pub(crate) moving: Vec<Recording>,
    pub(crate) tiles: Vec<Tile>,
    pub(crate) moments: Vec<Moment>,
    /// a quiet day's stills, and when each was
    pub(crate) stills: Vec<(String, Ms)>,
}

/// Read the day into `work`. `hour12`: how this home writes its times.
pub(crate) fn gather(
    st: &Store,
    home_id: &str,
    camera: &str,
    day: &Day,
    hour12: bool,
    work: &Path,
) -> Result<Gathered, Error> {
    let moving = moving(st, home_id, camera, day)?;
    let chosen = pick(&moving, MAX_TILES);
    let mut tiles = vec![];
    for (i, p) in chosen.iter().enumerate() {
        let file = format!("pic{i}.jpg");
        fs::write(work.join(&file), bytes(st, p.picture.as_deref().unwrap_or_default())?)?;
        let aspect = if p.width > 0 && p.height > 0 {
            f64::from(p.width) / f64::from(p.height)
        } else {
            16.0 / 9.0
        };
        let secs = ((p.end - p.start) / 1000).max(1);
        tiles.push(Tile {
            file,
            crop: crop(&p.boxes, aspect),
            label: format!("{}  ·  {secs} s", day.hhmm(p.start, hour12)),
        });
    }
    let moments = moments(st, home_id, camera, day, hour12, chosen, work)?;
    let stills = if moving.is_empty() {
        st.pieces(home_id, camera, Kind::Still, day.start, day.end)?
    } else {
        vec![]
    };
    let mut still_files = vec![];
    for (i, s) in spread(&stills, MAX_STILLS).iter().enumerate() {
        let file = format!("still{i:04}.jpg");
        fs::write(work.join(&file), bytes(st, &s.hash)?)?;
        still_files.push((file, s.t0));
    }
    Ok(Gathered {
        moving,
        tiles,
        moments,
        stills: still_files,
    })
}

/// The best of the chosen recordings, in the day's order, as videos.
fn moments(
    st: &Store,
    home_id: &str,
    camera: &str,
    day: &Day,
    hour12: bool,
    chosen: Vec<Recording>,
    work: &Path,
) -> Result<Vec<Moment>, Error> {
    let mut best = chosen;
    best.sort_by(|a, b| b.worth().total_cmp(&a.worth()));
    best.truncate(MAX_VIDEOS);
    best.sort_by_key(|p| p.start);
    let mut moments = vec![];
    for p in &best {
        let pieces: Vec<Piece> = st.recording_video(home_id, camera, &p.id)?;
        let Some(mp4) = video_bytes(st, &pieces)? else { continue };
        let chunks: Vec<&Piece> = pieces.iter().filter(|x| x.kind == Kind::Chunk).collect();
        let (Some(first), Some(last), Ok(split)) = (chunks.first(), chunks.last(), media::split(&mp4)) else {
            continue;
        };
        let frames: u64 = split.fragments.iter().map(|f| u64::from(f.samples)).sum();
        let secs = (last.t1 - first.t0) as f64 / 1000.0;
        if frames == 0 || secs <= 0.0 {
            continue;
        }
        let peak_at = p
            .picture
            .as_deref()
            .and_then(|h| st.piece(h).ok().flatten())
            .map_or(p.start, |x| x.t0);
        let file = format!("moment{}.mp4", moments.len());
        fs::write(work.join(&file), &mp4)?;
        moments.push(Moment {
            file,
            frames,
            secs,
            peak_s: (peak_at - first.t0) as f64 / 1000.0,
            label: day.hhmm(p.start, hour12),
        });
    }
    Ok(moments)
}
