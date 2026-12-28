//! Which computers are this camera's home. On the home network a camera sends over TLS to a
//! computer whose certificate no authority signed, so the camera remembers it: the one it first
//! joined, and the home's others as that one names them. From then on it sends to no other, and
//! never again without encryption: something else at that address gets nothing.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::adapters::files::write_safely::write_safely;

/// The computers of one home, as this camera knows them.
#[derive(Serialize, Deserialize, Clone, Default, PartialEq, Eq, Debug)]
pub struct Known {
    /// SHA-256 of their certificates
    pub certificates: Vec<String>,
    /// where their secure pages are
    pub port: u16,
}

pub(super) fn file(dir: &Path, home_id: &str) -> PathBuf {
    dir.join(format!("home-{home_id}.json"))
}

impl Known {
    /// None: this camera hasn't been let into that home yet (or not over TLS).
    pub fn load(dir: &Path, home_id: &str) -> Option<Self> {
        let k: Self = serde_json::from_slice(&std::fs::read(file(dir, home_id)).ok()?).ok()?;
        (!k.certificates.is_empty()).then_some(k)
    }

    pub fn save(&self, dir: &Path, home_id: &str) -> std::io::Result<()> {
        write_safely(&file(dir, home_id), &serde_json::to_vec(self).unwrap_or_default())
    }

    /// The home, which this camera is connected to, says these are all its computers.
    pub fn learn(dir: &Path, home_id: &str, certificates: Vec<String>) {
        let known = Self::load(dir, home_id)
            .filter(|k| k.certificates.iter().any(|c| certificates.contains(c)) && k.certificates != certificates);
        if let Some(Err(e)) = known.map(|k| Self { certificates, ..k }.save(dir, home_id)) {
            eprintln!("recorder: can't remember the home's computers: {e}");
        }
    }
}
