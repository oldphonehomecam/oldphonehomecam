//! Why something asked of the home, the server or the browser didn't work.

use protocol::Reason;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Failure {
    /// whoever was asked said why not
    Refused(Reason),
    /// an answer that says nothing but its status
    Http(u16),
    /// an answer that this page can't read
    Unreadable(String),
    /// no answer: it may have been done all the same
    Unreachable,
    MissingPiece,
    /// this device is full
    NoRoom,
    /// the browser didn't make the file
    NoFile,
    /// the camera gives no video
    NoVideo,
    /// the browser makes no video of this size
    NoEncoder {
        width: u32,
        height: u32,
    },
    /// this browser runs a camera in another tab
    OtherTab,
    NoKeyDatabase,
    CannotShare,
    /// the person closed what the browser asked
    Cancelled,
    /// the browser's own words
    Browser(String),
}

impl From<Reason> for Failure {
    fn from(reason: Reason) -> Self {
        Self::Refused(reason)
    }
}

impl From<serde_json::Error> for Failure {
    fn from(error: serde_json::Error) -> Self {
        Self::Unreadable(error.to_string())
    }
}
