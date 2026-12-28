//! What a recap is made of, and what it gives.

/// A finished recap: the picture, the video (none if no moment could be read), and a line for logs.
pub struct Built {
    pub picture: Vec<u8>,
    pub video: Option<Vec<u8>>,
    pub summary: String,
}

/// A tile: one picture cropped, scaled and labeled.
pub(crate) struct Tile {
    pub(crate) file: String,
    pub(crate) crop: (f64, f64, f64, f64),
    pub(crate) label: String,
}

/// A moment for the video: its file, frames, length, and where its peak is (s from its start).
pub(crate) struct Moment {
    pub(crate) file: String,
    pub(crate) frames: u64,
    pub(crate) secs: f64,
    pub(crate) peak_s: f64,
    pub(crate) label: String,
}
