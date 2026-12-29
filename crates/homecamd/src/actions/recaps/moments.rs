//! A day's moments: the best of the recordings chosen for its recap, in the day's order, each written as a
//! video with where its movement peaks.

use std::fs;
use std::path::Path;

use domain::{Kind, Piece, Recording};
use shared::Error;
use storage::Store;

use crate::actions::recaps::footage::video_bytes;
use crate::models::recaps::day::Day;
use crate::models::recaps::scenes::Moment;

/// the moments in a recap's video
pub(crate) const MAX_VIDEOS: usize = 5;

/// The best of the chosen recordings, in the day's order, as videos.
pub(crate) fn moments(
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
        let pieces: Vec<Piece> = st.recordings().video(home_id, camera, &p.id)?;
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
            .and_then(|h| st.pieces().get(h).ok().flatten())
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
