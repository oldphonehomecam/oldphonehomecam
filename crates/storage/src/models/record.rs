//! The recording's record that a piece carries.

use domain::{Kind, Piece, Recording};

/// The video's record a recording piece carries, and its JSON. It is of the piece's own home and
/// camera, which whoever let the piece in has checked, whatever the record says: a camera moved to
/// another home still names its old one, and none may write into a home it isn't in.
pub(crate) fn record(p: &Piece, bytes: &[u8]) -> Option<(Recording, String)> {
    if p.kind != Kind::Recording {
        return None;
    }
    let rec: Recording = serde_json::from_slice(bytes).ok()?;
    if rec.home_id == p.home_id && rec.camera == p.camera {
        return Some((rec, String::from_utf8_lossy(bytes).into_owned()));
    }
    let rec = Recording {
        home_id: p.home_id.clone(),
        camera: p.camera.clone(),
        ..rec
    };
    let json = serde_json::to_string(&rec).ok()?;
    Some((rec, json))
}
