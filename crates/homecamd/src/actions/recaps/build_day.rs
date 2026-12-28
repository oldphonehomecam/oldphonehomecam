//! Builds the recap of one camera's day.

use std::path::Path;
use std::sync::Mutex;

use shared::home_time;
use shared::Error;
use storage::Store;

use crate::actions::recaps::gather::{gather, Gathered, MAX_TILES};
use crate::adapters::ffmpeg::recaps::day_picture::picture;
use crate::adapters::ffmpeg::recaps::fonts::fonts;
use crate::adapters::ffmpeg::recaps::moments_video::video;
use crate::adapters::ffmpeg::recaps::time_lapse::timelapse;
use crate::models::recaps::day::Day;
use crate::models::recaps::scenes::{Built, Tile};
use crate::services::recaps::crop::crop;
use crate::services::recaps::pick::spread;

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
    let Gathered {
        moving,
        tiles,
        moments,
        stills,
    } = gather(&store.lock().expect("store lock"), home_id, camera, day, hour12, work)?;

    let fonts = fonts(work);
    let mut per_hour = [0.0; 24];
    for p in &moving {
        per_hour[day.clock(p.start).hour().clamp(0, 23) as usize] += (p.end - p.start) as f64 / 60_000.0;
    }
    if !moving.is_empty() {
        let mins: f64 = per_hour.iter().sum();
        let n = moving.len();
        let subtitle = format!(
            "{n} {} with movement, {} in all",
            if n == 1 { "recording" } else { "recordings" },
            minutes(mins)
        );
        let picture = picture(
            work,
            &fonts,
            &format!("{label}  ·  {date}"),
            &subtitle,
            &per_hour,
            &tiles,
        )?;
        let video = if moments.is_empty() {
            None
        } else {
            Some(video(work, &fonts, &moments)?)
        };
        let summary = format!("{n} recordings, {} tiles, {} moments", tiles.len(), moments.len());
        return Ok(Some(Built {
            picture,
            video,
            summary,
        }));
    }
    if stills.is_empty() {
        return Ok(None);
    }
    // a quiet day: some of its stills, and all of them as a time-lapse
    let tiles: Vec<Tile> = spread(&stills, MAX_TILES)
        .into_iter()
        .map(|(file, t)| Tile {
            file,
            crop: crop(&[], 16.0 / 9.0),
            label: day.hhmm(t, hour12),
        })
        .collect();
    let picture = picture(
        work,
        &fonts,
        &format!("{label}  ·  {date}"),
        "No movement this day",
        &per_hour,
        &tiles,
    )?;
    let files: Vec<String> = stills.iter().map(|(f, _)| f.clone()).collect();
    let (from, to) = (
        stills.first().map_or(day.start, |s| s.1),
        stills.last().map_or(day.end, |s| s.1),
    );
    let video = timelapse(
        work,
        &fonts,
        &files,
        &format!("{}–{} time-lapse", day.hhmm(from, hour12), day.hhmm(to, hour12)),
    )?;
    Ok(Some(Built {
        picture,
        video: Some(video),
        summary: format!("quiet, {} stills", files.len()),
    }))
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
