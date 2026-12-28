//! What can go wrong with the microphone and the speaker.

/// Why the microphone can't be used.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NoMic {
    Blocked,
    Missing,
    /// the page isn't on HTTPS, so browsers don't offer it
    Insecure,
    Failed,
}

pub enum SpeakError {
    Busy,
    NeedsTap,
    Browser,
}
