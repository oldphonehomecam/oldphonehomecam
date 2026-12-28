//! What the server's answers about the account mean, in words.

use crate::locales::w;
use crate::models::failure::Failure;
use protocol::answers::LoginsEnded;

/// What a reply says of the other logins it ended (each login counts, not each device).
pub(crate) fn logged_out(ended: LoginsEnded) -> &'static str {
    if ended.logged_out == 0 {
        w().account.no_other_device_was_logged
    } else {
        w().account.every_other_device_is_logged
    }
}

/// The sentence for a failure: no answer, or `other`.
pub(crate) fn refused(failure: &Failure, other: &'static str) -> &'static str {
    if *failure == Failure::Unreachable {
        w().login.cant_connect_right_now_check
    } else {
        other
    }
}
