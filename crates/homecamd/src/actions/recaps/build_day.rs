//! Builds the recap of one camera's day.

use std::path::Path;
use std::sync::Mutex;

use domain::Recording;
use shared::home_time;
use shared::Error;
use storage::Store;

use crate::actions::recaps::gather::{gather, Gathered};
use crate::actions::recaps::quiet_day::quiet_day;
use crate::adapters::ffmpeg::recaps::day_picture::picture;
use crate::adapters::ffmpeg::recaps::fonts::{fonts, Fonts};
use crate::adapters::ffmpeg::recaps::moments_video::video;
use crate::models::recaps::day::Day;
use crate::models::recaps::scenes::Built;

/// Build one camera's recap of `day` in `work` (an empty folder). `None`: nothing to show.
pub fn build(
    store: &Mutex<Store>,
    home_id: &str,
    camera: &str,
    label: &str,
    day: &Day,
    work: &Path,
) -> Result<Option<Built>, Error> {
    let date = day.clock(day.start).strftime("%a %d %b %Y").to_string();
    let hour12 = home_time::hour12(&store.lock().expect("store lock"));
    // read what is needed with the store locked, then draw without it
    let gathered = gather(&store.lock().expect("store lock"), home_id, camera, day, hour12, work)?;
    let fonts = fonts(work);
    let title = format!("{label}  ·  {date}");
    if !gathered.moving.is_empty() {
        return busy_day(work, &fonts, &title, day, gathered).map(Some);
    }
    if gathered.stills.is_empty() {
        return Ok(None);
    }
    quiet_day(work, &fonts, &title, (day, hour12), &gathered.stills).map(Some)
}

/// The recap of a day with movement: its best recordings' pictures with how busy each hour was, and a
/// video of its best moments.
fn busy_day(work: &Path, fonts: &Fonts, title: &str, day: &Day, gathered: Gathered) -> Result<Built, Error> {
    let Gathered {
        moving, tiles, moments, ..
    } = gathered;
    let per_hour = per_hour(day, &moving);
    let mins: f64 = per_hour.iter().sum();
    let n = moving.len();
    let subtitle = format!(
        "{n} {} with movement, {} in all",
        if n == 1 { "recording" } else { "recordings" },
        minutes(mins)
    );
    let picture = picture(work, fonts, title, &subtitle, &per_hour, &tiles)?;
    let video = if moments.is_empty() {
        None
    } else {
        Some(video(work, fonts, &moments)?)
    };
    let summary = format!("{n} recordings, {} tiles, {} moments", tiles.len(), moments.len());
    Ok(Built {
        picture,
        video,
        summary,
    })
}

/// The minutes of movement in each hour of the day.
fn per_hour(day: &Day, moving: &[Recording]) -> [f64; 24] {
    let mut per_hour = [0.0; 24];
    for p in moving {
        per_hour[day.clock(p.start).hour().clamp(0, 23) as usize] += (p.end - p.start) as f64 / 60_000.0;
    }
    per_hour
}

pub(crate) fn minutes(m: f64) -> String {
    if m < 1.0 {
        format!("{} s", (m * 60.0).round())
    } else if m < 90.0 {
        format!("{} min", m.round())
    } else {
        format!("{:.1} h", m / 60.0)
    }
}
