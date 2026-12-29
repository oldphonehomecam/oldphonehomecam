//! A quiet day's recap, for a camera that saw no movement: some of its stills, and all of them as a
//! time-lapse.

use std::path::Path;

use domain::{crop, Ms};
use shared::Error;

use crate::actions::recaps::gather::MAX_TILES;
use crate::adapters::ffmpeg::recaps::day_picture::picture;
use crate::adapters::ffmpeg::recaps::fonts::Fonts;
use crate::adapters::ffmpeg::recaps::time_lapse::timelapse;
use crate::models::recaps::day::Day;
use crate::models::recaps::scenes::{Built, Tile};
use crate::services::recaps::pick::spread;

/// The recap of a quiet `day` from its `stills` (files in `work`, and when each was), headed `title`.
pub(crate) fn quiet_day(
    work: &Path,
    fonts: &Fonts,
    title: &str,
    (day, hour12): (&Day, bool),
    stills: &[(String, Ms)],
) -> Result<Built, Error> {
    let tiles: Vec<Tile> = spread(stills, MAX_TILES)
        .into_iter()
        .map(|(file, t)| Tile {
            file,
            crop: crop(&[], 16.0 / 9.0),
            label: day.hhmm(t, hour12),
        })
        .collect();
    let picture = picture(work, fonts, title, "No movement this day", &[0.0; 24], &tiles)?;
    let files: Vec<String> = stills.iter().map(|(f, _)| f.clone()).collect();
    let (from, to) = (
        stills.first().map_or(day.start, |s| s.1),
        stills.last().map_or(day.end, |s| s.1),
    );
    let video = timelapse(
        work,
        fonts,
        &files,
        &format!("{}–{} time-lapse", day.hhmm(from, hour12), day.hhmm(to, hour12)),
    )?;
    Ok(Built {
        picture,
        video: Some(video),
        summary: format!("quiet, {} stills", files.len()),
    })
}
