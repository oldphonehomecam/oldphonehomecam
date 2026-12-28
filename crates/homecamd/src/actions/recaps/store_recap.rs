//! Keeps a recap in the store, over an older one of the same day.

use domain::{Kind, Piece};
use jiff::Timestamp;
use shared::Error;
use storage::Store;

use crate::models::recaps::day::Day;

pub(crate) const KEEP_VIDEO_DAYS: i64 = 90;

/// Store a day's recap, replacing an older build. Its video only while within the days videos
/// are kept.
pub(crate) fn keep(
    st: &Store,
    home_id: &str,
    camera: &str,
    day: &Day,
    picture: &[u8],
    video: Option<&[u8]>,
    now: Timestamp,
) -> Result<(), Error> {
    // a build number that only grows (the clock, or past the last build)
    let last = st
        .pieces()
        .list(home_id, camera, Kind::Recap, day.start, day.start + 1)?
        .iter()
        .map(|p| p.seq)
        .max()
        .unwrap_or(0);
    let seq = (now.as_second() as u32).max(last + 1);
    let put = |st: &Store, kind: Kind, bytes: &[u8]| {
        st.pieces().put(
            &Piece::new(home_id, camera, kind, day.start, day.end, None, seq, bytes),
            bytes,
        )
    };
    put(st, Kind::Recap, picture)?;
    match video.filter(|_| day.end > now.as_millisecond() - KEEP_VIDEO_DAYS * 86_400_000) {
        Some(v) => {
            put(st, Kind::RecapVideo, v)?;
        }
        None => {
            st.pieces()
                .delete_recaps(home_id, camera, Kind::RecapVideo, day.start, day.start + 1)?;
        }
    }
    Ok(())
}
