//! What a new password replaces, and saving it there.

use crate::adapters::http;
use crate::models::res::Res;
use protocol::answers::{LoginsEnded, Me};
use serde_json::json;

/// What the new password replaces.
#[derive(Clone)]
pub(crate) enum NewPassword {
    /// the temporary password just used to log in, kept in memory from the form
    Temporary { email: String, current: String },
    /// the token of the emailed link
    Reset(String),
}

impl NewPassword {
    /// Saves it; false when the person has to log in with it: a reset doesn't log in to an account with
    /// a 6-digit code.
    pub(crate) async fn save(self, new: String) -> Res<bool> {
        match self {
            Self::Temporary { current, .. } => {
                let body = json!({ "current": current, "new": new });
                http::read::<LoginsEnded>("POST", "/api/me/password", Some(body)).await?;
                Ok(true)
            }
            Self::Reset(token) => {
                let body = json!({ "token": token, "password": new });
                let me: Me = http::read("POST", "/api/password/reset", Some(body)).await?;
                Ok(me.logged_in())
            }
        }
    }

    pub(crate) fn email(&self) -> Option<&str> {
        match self {
            Self::Temporary { email, .. } if !email.is_empty() => Some(email),
            _ => None,
        }
    }
}
