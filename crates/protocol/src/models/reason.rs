//! Why something was refused or didn't work: a code, with its details, that each app puts in its own
//! words. No program looks for words in another one's text.

use serde::{Deserialize, Serialize};
use std::fmt::Display;

/// Travels as `{"code": "wrong_password", "left": 3}`. In English, for logs and
/// terminals, through [`Display`].
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
#[serde(tag = "code", rename_all = "snake_case")]
pub enum Reason {
    // the two programs
    /// this app is out of date for its home, or the home for it
    OtherVersion,
    /// a field that no app of this version sends
    BadRequest,
    /// something broke on the other side; `detail` is for whoever looks after it
    Failed {
        #[serde(default, skip_serializing_if = "String::is_empty")]
        detail: String,
    },
    // logging in
    LoginNeeded,
    /// the login is older than this change allows
    FreshLoginNeeded,
    /// the login was made with a temporary password
    OwnPasswordNeeded,
    Suspended,
    EmailNeeded,
    /// `left`: wrong tries before waits start
    WrongPassword {
        left: u32,
    },
    CodeNeeded,
    WrongCode {
        left: u32,
    },
    /// too many tries
    Wait {
        seconds: u64,
    },
    PasskeyUnknown,
    PasskeyFailed,
    /// this passkey is the account's only way in
    OnlyWayIn,
    /// shorter or longer than [`MIN_PASSWORD`](crate::MIN_PASSWORD) to [`MAX_PASSWORD`](crate::MAX_PASSWORD)
    PasswordLength,
    BadEmail,
    /// this server can't send email
    NoEmail,
    LinkExpired,

    // homes
    NoSuchHome,
    NameLength {
        most: u32,
    },
    /// the account's plan doesn't have this
    PlanNeeded,
    /// this month's watching is used up
    LimitReached,
    /// the home computer isn't connected
    HomeOffline,
    /// only on the home's own network
    NotAtHome,
    /// a new home is set up on its own computer, once
    SetUpAtComputer,
    /// another computer of the home is in charge: its `page`, or none yet
    NotInCharge {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        page: Option<String>,
    },
    /// no place ticked where the video is kept
    NoPlace,

    // cameras
    /// the owner hasn't let this camera in yet
    CameraWaits,
    CameraRemoved,
    /// the camera didn't prove that it is the one it says
    CameraUnproven,
    CameraOffline,
    /// it stays with the home computer that records it
    CameraStays,

    // videos
    VideoGone,
    /// kept at home, and the home computer is offline
    VideoAtHome,
    /// kept on its camera, which is offline
    VideoOnCamera,

    // the owner's voice
    BadSound,
    /// this camera has no speaker
    CantPlay,
    StillPlaying,
    /// a browser plays sound only on a page someone touched
    NeedsTap,
    SpeakerFailed,
    NoAnswer,

    // the home's computers
    NotAsking,
    NoSuchComputer,
    IsMain,
    IsInCharge,

    // Wi-Fi cameras
    NotACameraAddress,
    /// no camera has that name on the network
    CameraNotFound,
    AddressElsewhere,
    NoSuchCamera,
    TooManyCameras {
        most: u32,
    },

    /// a code of a newer program
    #[serde(other)]
    Unknown,
}

impl Reason {
    /// Something broke: its error, for whoever looks after the program.
    #[allow(
        clippy::needless_pass_by_value,
        reason = "used as map_err(Reason::failed), which passes the error by value"
    )]
    pub fn failed(error: impl Display) -> Self {
        Self::Failed {
            detail: error.to_string(),
        }
    }
}

impl std::error::Error for Reason {}

/// A refusal that travelled as an error stays itself; anything else broke.
impl From<Box<dyn std::error::Error + Send + Sync>> for Reason {
    fn from(error: Box<dyn std::error::Error + Send + Sync>) -> Self {
        match error.downcast::<Self>() {
            Ok(reason) => *reason,
            Err(error) => Self::failed(error),
        }
    }
}
