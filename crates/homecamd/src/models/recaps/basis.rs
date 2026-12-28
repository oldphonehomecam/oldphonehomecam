//! What a day's recap was built from, and whether there is more now.

/// What a day's recap was built from: its movement recordings (`id:rev`) and how many stills.
/// Kept per day in the store (kv `recap:{camera}:{date}`).
#[derive(serde::Serialize, serde::Deserialize, PartialEq, Debug, Default)]
pub(crate) struct Basis {
    pub(crate) recordings: Vec<String>,
    pub(crate) stills: usize,
}

impl Basis {
    /// Footage arrived that the recap lacks: a new or changed recording, or (for a quiet day's
    /// time-lapse) 10 more stills. Footage that went away does not count: the disk floor takes
    /// old video, and the recap is all that is left of it.
    pub(crate) fn grew(&self, now: &Self) -> bool {
        now.recordings.iter().any(|p| !self.recordings.contains(p)) || now.stills >= self.stills + 10
    }
}
