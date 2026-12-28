//! Every reason in English, for logs and terminals.

use crate::models::password::{MAX_PASSWORD, MIN_PASSWORD};
use crate::models::reason::Reason;
use std::fmt::{Display, Formatter, Result};

impl Display for Reason {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        let text = match self {
            Self::Failed { detail } if !detail.is_empty() => return f.write_str(detail),
            Self::WrongPassword { left } => return write!(f, "wrong password: {left} tries left"),
            Self::WrongCode { left } => return write!(f, "wrong code: {left} tries left"),
            Self::Wait { seconds } => return write!(f, "too many tries: wait {seconds} s"),
            Self::PasswordLength => return write!(f, "a password has {MIN_PASSWORD} to {MAX_PASSWORD} characters"),
            Self::NameLength { most } => return write!(f, "a name has 1 to {most} characters"),
            Self::TooManyCameras { most } => return write!(f, "this home has {most} Wi-Fi cameras already"),
            Self::OtherVersion => "this app is out of date for its home, or the home for it: update both",
            Self::BadRequest => "not a request of this version",
            Self::Failed { .. } => "it failed",
            Self::Unknown => "a reason this version doesn't know",
            Self::LoginNeeded => "log in first",
            Self::FreshLoginNeeded => "log in again first",
            Self::OwnPasswordNeeded => "choose your own password first",
            Self::Suspended => "account suspended",
            Self::EmailNeeded => "email needed",
            Self::CodeNeeded => "code needed",
            Self::PasskeyUnknown => "that passkey isn't known here",
            Self::PasskeyFailed => "the passkey couldn't be checked",
            Self::OnlyWayIn => "this is your only way in",
            Self::BadEmail => "not an email address",
            Self::NoEmail => "email is not set up",
            Self::LinkExpired => "this link has expired or was used",
            Self::NoSuchHome => "no such home",
            Self::PlanNeeded => "the plan doesn't have this",
            Self::LimitReached => "this month's watching is used up",
            Self::HomeOffline => "the home computer is offline",
            Self::NotAtHome => "only on the home network",
            Self::SetUpAtComputer => "this is done once, on the home computer itself",
            Self::NotInCharge { .. } => "this computer of the home isn't in charge",
            Self::NoPlace => "tick at least one place to keep the video",
            Self::CameraWaits => "waiting for the owner to approve this camera",
            Self::CameraRemoved => "the owner removed this camera",
            Self::CameraUnproven => "the camera's key did not check out",
            Self::CameraOffline => "the camera is offline",
            Self::CameraStays => "this camera belongs to its home computer's Wi-Fi",
            Self::VideoGone => "no such video here",
            Self::VideoAtHome => "this video is kept at home, and the home computer is offline",
            Self::VideoOnCamera => "this video is kept on the camera, which is offline",
            Self::BadSound => "not a voice message of at most 30 seconds",
            Self::CantPlay => "this camera can't play sound",
            Self::StillPlaying => "it's still playing the last message",
            Self::NeedsTap => "its page needs a tap first",
            Self::SpeakerFailed => "its speaker didn't work",
            Self::NoAnswer => "no answer came",
            Self::NotAsking => "it isn't asking any more: look at its screen",
            Self::NoSuchComputer => "no such computer in this home",
            Self::IsMain => "it is the home's main computer: make another one the main first",
            Self::IsInCharge => "it is in charge now: wait until the main one is back",
            Self::NotACameraAddress => "not a camera's address",
            Self::CameraNotFound => "no camera has that name on this network",
            Self::AddressElsewhere => "that address isn't on the home network",
            Self::NoSuchCamera => "the home doesn't have this camera any more",
        };
        f.write_str(text)
    }
}
