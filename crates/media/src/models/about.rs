//! What a saved video says about itself.

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct About {
    pub title: String,
    /// who made it (the "artist"): the camera, or the home for a whole day
    pub source: String,
    /// what it belongs to (the "album"): the home
    pub home: String,
    pub comment: String,
    /// when it was filmed, UTC ms
    pub at: i64,
    /// the same as the home's clock showed it: `2026-12-21T20:15:03-0300`
    pub local: String,
}
