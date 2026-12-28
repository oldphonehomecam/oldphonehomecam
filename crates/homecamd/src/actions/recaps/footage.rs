//! What the store has of a day.

use domain::{Kind, Piece, Recording};
use shared::Error;
use storage::Store;

use crate::models::recaps::basis::Basis;
use crate::models::recaps::day::Day;

impl Basis {
    pub(crate) fn of(store: &Store, home_id: &str, camera: &str, day: &Day) -> Result<Self, Error> {
        let recordings = moving(store, home_id, camera, day)?
            .iter()
            .map(|p| format!("{}:{}", p.id, p.rev))
            .collect();
        Ok(Self {
            recordings,
            stills: store
                .pieces()
                .list(home_id, camera, Kind::Still, day.start, day.end)?
                .len(),
        })
    }
}

/// The day's movement recordings whose picture this store has (old days lose pieces to the disk
/// floor, video first).
pub(crate) fn moving(store: &Store, home_id: &str, camera: &str, day: &Day) -> Result<Vec<Recording>, Error> {
    let mut v = store.recordings().list(home_id, camera, day.start, day.end)?;
    v.retain(|p| {
        p.start >= day.start
            && !p.open
            && p.is_movement()
            && p.picture
                .as_deref()
                .is_some_and(|h| store.pieces().has(h).unwrap_or(false))
    });
    Ok(v)
}

/// A moment bytes (init and chunks), unless a piece of it is gone.
pub(crate) fn video_bytes(store: &Store, pieces: &[Piece]) -> Result<Option<Vec<u8>>, Error> {
    let mut mp4 = vec![];
    for x in pieces {
        match store.pieces().read(&x.hash)? {
            Some(b) => mp4.extend(b),
            None => return Ok(None),
        }
    }
    Ok(Some(mp4))
}

pub(crate) fn bytes(store: &Store, hash: &str) -> Result<Vec<u8>, Error> {
    store
        .pieces()
        .read(hash)?
        .ok_or_else(|| format!("piece {hash} is missing").into())
}
