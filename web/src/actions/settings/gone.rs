//! A camera left its home: what the page behind its settings says.

use crate::locales::{fill, w};

/// Why a camera's settings close: it isn't in this home any more.
pub(crate) enum Gone {
    /// its name
    Removed(String),
    /// its name, and the home it is in now
    Moved(String, String),
}

impl Gone {
    /// For a screen reader.
    pub(crate) fn said(&self) -> String {
        match self {
            Self::Removed(name) => fill(w().camera_settings.was_removed, &[("name", &name)]),
            Self::Moved(name, to) => fill(w().settings.is_in_now, &[("name", &name), ("to", &to)]),
        }
    }

    /// The notice on the page behind: tone, line 1, line 2.
    pub(crate) fn notice(&self) -> (&'static str, String, String) {
        let more = match self {
            Self::Removed(_) => w().camera_settings.to_have_it_back_start,
            Self::Moved(..) => w().retention.with_all_its_videos_its,
        };
        ("ok", self.said(), more.into())
    }
}
