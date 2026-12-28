//! The version of the messages. Programs of different ones don't talk.

use serde::Deserialize;

/// Protocol version, sent in [`Msg::Hello`]. Programs of different ones don't talk ([`other_version`]).
pub const VERSION: u32 = 3;

/// What one of another version is told.
pub const OTHER_VERSION: &str =
    "this app is out of date for its home, or the home for it: update both (in a browser: reload the page)";

/// Is this a first message from a program of another version? Its words may differ, so only what
/// never changes is read: the tag and the version.
pub fn other_version(text: &str) -> bool {
    #[derive(Deserialize)]
    struct Hello {
        t: String,
        version: u32,
    }
    serde_json::from_str::<Hello>(text).is_ok_and(|h| h.t == "hello" && h.version != VERSION)
}
