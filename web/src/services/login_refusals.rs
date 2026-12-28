//! Reads why a login didn't work from the server's or the home computer's answer.

use crate::models::failure::Failure;
use crate::models::login_refusal::LoginRefusal;
use protocol::Reason;

impl From<&Failure> for LoginRefusal {
    fn from(failure: &Failure) -> Self {
        let reason = match failure {
            Failure::Unreachable => return Self::Unreachable,
            Failure::Refused(reason) => reason,
            _ => return Self::Failed,
        };
        match *reason {
            Reason::EmailNeeded => Self::EmailNeeded,
            Reason::Suspended => Self::Suspended,
            Reason::PasskeyUnknown => Self::PasskeyUnknown,
            Reason::PasskeyFailed => Self::PasskeyFailed,
            Reason::WrongPassword { left } => Self::Wrong { code: false, left },
            Reason::WrongCode { left } => Self::Wrong { code: true, left },
            Reason::CodeNeeded => Self::CodeNeeded,
            Reason::Wait { seconds } => Self::Wait(seconds),
            _ => Self::Failed,
        }
    }
}

/// An email address as the server keeps it.
pub(crate) fn email_of(typed: &str) -> String {
    typed.trim().to_lowercase()
}
