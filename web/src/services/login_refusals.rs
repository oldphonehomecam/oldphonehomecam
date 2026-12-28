//! Reads why a login didn't work from the server's or the home computer's answer.

use crate::models::login_refusal::LoginRefusal;
use crate::models::refusal::Refusal;

impl LoginRefusal {
    /// From the words of a refusal ("wrong password: 3 tries left", "code needed", "wrong code: 2
    /// tries left", "too many wrong tries: wait 8 s"; older servers say "wrong password or code").
    pub(crate) fn of(e: &str) -> Self {
        let e = e.trim();
        if e == "code needed" {
            Self::CodeNeeded
        } else if let Some(w) = e.strip_prefix("too many wrong tries: wait ") {
            Self::Wait(first_num(w).unwrap_or(60))
        } else if let Some(r) = e.strip_prefix("wrong code") {
            Self::Wrong {
                code: true,
                left: first_num(r),
            }
        } else if let Some(r) = e.strip_prefix("wrong password") {
            // an older server's "wrong password or code" has no number: tries left unknown
            Self::Wrong {
                code: false,
                left: first_num(r),
            }
        } else if e == "disconnected" {
            Self::Unreachable
        } else {
            Self::Failed
        }
    }
}

/// The first number in `s`.
pub(crate) fn first_num<T: std::str::FromStr>(s: &str) -> Option<T> {
    s.split(|c: char| !c.is_ascii_digit())
        .find(|x| !x.is_empty())?
        .parse()
        .ok()
}

/// An email address as the server keeps it.
pub(crate) fn email_of(typed: &str) -> String {
    typed.trim().to_lowercase()
}

/// A cloud login's refusal (`passkey`: a passkey's).
pub(crate) fn cloud_refusal(e: &Refusal, passkey: bool) -> LoginRefusal {
    let why = e.body.trim();
    match e.status {
        0 => LoginRefusal::Unreachable,
        401 if why == "email needed" => LoginRefusal::EmailNeeded,
        401 if passkey && why == "that passkey isn't known here" => LoginRefusal::PasskeyUnknown,
        401 if passkey => LoginRefusal::PasskeyFailed,
        401 | 429 => LoginRefusal::of(why),
        403 if why == "account suspended" => LoginRefusal::Suspended,
        _ => LoginRefusal::Failed,
    }
}
