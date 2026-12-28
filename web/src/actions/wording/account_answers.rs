//! What the server's answers about the account mean, in words.

use crate::locales::w;
use crate::models::refusal::Refusal;

/// What a reply says of the other logins it ended (each login counts, not each device).
pub(crate) fn logged_out(body: &str) -> &'static str {
    let n = serde_json::from_str::<serde_json::Value>(body)
        .ok()
        .and_then(|v| v["logged_out"].as_u64());
    if n == Some(0) {
        w().account.no_other_device_was_logged
    } else {
        w().account.every_other_device_is_logged
    }
}

/// The sentence for a refusal: no answer, or `other`.
pub(crate) fn refused(e: &Refusal, other: &'static str) -> &'static str {
    if e.status == 0 {
        w().login.cant_connect_right_now_check
    } else {
        other
    }
}
