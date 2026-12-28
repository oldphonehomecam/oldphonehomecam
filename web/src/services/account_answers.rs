//! What the server's answers and links about an account mean.

use crate::models::failure::Failure;
use protocol::Reason;
use serde_json::Value;

/// This cloud login was made with the temporary password: nothing else works until the person
/// chooses their own.
pub(crate) fn must_change(me: &Value) -> bool {
    me["lan"].as_bool() != Some(true) && me["must_change_password"].as_bool() == Some(true)
}

/// Whether a reset's answer logged this browser in (`{"authenticated": false}`: the account has a
/// 6-digit code, so it logs in with the new password and the code).
pub(crate) fn logged_in(body: &str) -> bool {
    serde_json::from_str::<Value>(body).map_or(true, |v| v["authenticated"].as_bool() != Some(false))
}

/// The emailed link's token, from the address's fragment (`#t=…`): browsers send a fragment
/// nowhere, not even to the server, nor in a `Referer`.
pub(crate) fn link_token(hash: &str) -> Option<String> {
    let fragment = hash.strip_prefix('#').unwrap_or(hash);
    fragment
        .split('&')
        .find_map(|pair| pair.strip_prefix("t="))
        .filter(|t| !t.is_empty())
        .map(String::from)
}

/// Adding or removing a passkey takes a login of the last 10 minutes: this one is older.
pub(crate) fn login_too_old(failure: &Failure) -> bool {
    *failure == Failure::Refused(Reason::FreshLoginNeeded)
}
