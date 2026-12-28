//! What a camera's stage shows: live, a video or the day's film, and the message over it.

use domain::{Ms, Recording};

/// What the stage shows.
#[derive(Clone, PartialEq, Debug)]
pub(crate) enum Mode {
    Idle,
    Live,
    /// one of the day's videos, still: nobody asked to play it yet
    Still(Recording),
    Past(Recording),
    /// the camera's own film of the day starting then (its home computer made it)
    Summary(Ms),
}

/// A message on the picture: title, line, and whether "Try again" helps.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct Note {
    pub(crate) title: String,
    pub(crate) line: String,
    pub(crate) retry: bool,
    pub(crate) connection_lost: bool,
}

pub(crate) fn note(title: impl Into<String>, line: impl Into<String>, retry: bool) -> Note {
    Note {
        title: title.into(),
        line: line.into(),
        retry,
        connection_lost: false,
    }
}

/// The camera's film of a day: its day, picture (hash, and object URL once loaded) and video (hash).
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct Sum {
    pub(crate) day: Ms,
    pub(crate) pic: Option<String>,
    pub(crate) url: Option<String>,
    pub(crate) video: Option<String>,
}

/// What to show of a day once its list is here: a video, playing or still; or the camera's newest.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) enum Then {
    Video(String, bool),
    Newest,
}
