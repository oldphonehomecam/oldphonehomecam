//! A thing to check, and where it leads.

/// Where a thing to check leads.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) enum Lead {
    Nowhere,
    /// a camera, by its id
    Camera(String),
    /// how long videos are kept
    Kept,
}

/// Something that needs a look, in words: what, more about it, what to do.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct Problem {
    /// something doesn't work now, or video is lost; else it works and needs someone
    pub broken: bool,
    pub headline: String,
    pub(crate) short_headline: Option<String>,
    pub detail: String,
    pub todo: String,
    pub lead: Lead,
}
