//! What can go wrong with the microphone.

/// Why the microphone can't be used.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NoMic {
    Blocked,
    Missing,
    /// the page isn't on HTTPS, so browsers don't offer it
    Insecure,
    Failed,
}
