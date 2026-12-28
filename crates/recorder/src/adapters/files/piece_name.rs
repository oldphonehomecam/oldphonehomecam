//! A piece's place in the outbox, as its file's name.

use domain::{Kind, Piece};

pub(crate) fn name(p: &Piece) -> String {
    format!(
        "{}_{}_{}_{}_{}_{}",
        p.t0,
        p.t1,
        p.kind.name(),
        p.recording.as_deref().unwrap_or("-"),
        p.seq,
        p.hash
    )
}

pub(crate) fn parse(home_id: &str, camera: &str, name: &str, size: u64) -> Option<Piece> {
    let f: Vec<&str> = name.split('_').collect();
    let [t0, t1, kind, recording, seq, hash] = f[..] else {
        return None;
    };
    Some(Piece {
        hash: hash.into(),
        home_id: home_id.into(),
        camera: camera.into(),
        kind: Kind::parse(kind)?,
        t0: t0.parse().ok()?,
        t1: t1.parse().ok()?,
        recording: (recording != "-").then(|| recording.to_string()),
        seq: seq.parse().ok()?,
        size,
        held: false,
    })
}
