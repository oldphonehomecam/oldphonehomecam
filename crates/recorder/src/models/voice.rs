//! What the owner says.

/// A message to play.
pub struct Voice {
    /// percent
    pub volume: u8,
    /// one channel, [`protocol::voice::RATE`] samples a second
    pub pcm: Vec<i16>,
}
