//! What is being done to a video: saved, shared or deleted.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum VideoJob {
    Save,
    Share,
    Delete,
}

/// A video's job: its busy label, its message line (tone "ok", "err", or "" while working), and
/// whether a file waits for "Share now".
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub(crate) struct Job {
    pub(crate) busy: Option<VideoJob>,
    pub(crate) line: String,
    pub(crate) tone: &'static str,
    pub(crate) ready: bool,
}
