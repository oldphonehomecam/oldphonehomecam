//! Reads what a recap needs from the store into files.

use std::fs;
use std::path::Path;

use domain::{Kind, Ms, Recording};
use shared::Error;
use storage::Store;

use crate::actions::recaps::footage::{bytes, moving};
use crate::actions::recaps::moments::moments;
use crate::models::recaps::day::Day;
use crate::models::recaps::scenes::{Moment, Tile};
use crate::services::recaps::pick::{pick, spread};
use domain::crop;

pub(crate) const MAX_TILES: usize = 9;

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
    let tiles = tiles(st, day, hour12, &chosen, work)?;
    let moments = moments(st, home_id, camera, day, hour12, chosen, work)?;
    let stills = if moving.is_empty() {
        st.pieces().list(home_id, camera, Kind::Still, day.start, day.end)?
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

/// The chosen recordings' pictures, cropped to what moved, each with when it was and how long.
fn tiles(st: &Store, day: &Day, hour12: bool, chosen: &[Recording], work: &Path) -> Result<Vec<Tile>, Error> {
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
    Ok(tiles)
}
