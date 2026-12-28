//! A piece's file name in an outbox: `<t0>_<t1>_<kind>_<recording|->_<seq>_<hash>`.

use crate::models::kind::Kind;
use crate::models::piece::Piece;

impl Piece {
    /// The name its file has in a camera's outbox.
    pub fn outbox_name(&self) -> String {
        let recording = self.recording.as_deref().unwrap_or("-");
        format!(
            "{}_{}_{}_{recording}_{}_{}",
            self.t0,
            self.t1,
            self.kind.name(),
            self.seq,
            self.hash
        )
    }

    /// The piece a file in an outbox stands for, from its name and size.
    pub fn from_outbox_name(home_id: &str, camera: &str, name: &str, size: u64) -> Option<Self> {
        let f: Vec<&str> = name.split('_').collect();
        let [t0, t1, kind, recording, seq, hash] = f[..] else {
            return None;
        };
        Some(Self {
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
}
