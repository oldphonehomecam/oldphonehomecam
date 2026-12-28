//! Why a setting or a login's change didn't work, in a sentence of ours.

use crate::actions::wording::reasons::reason_sentence;
use crate::locales::{fill, w};
use crate::models::failure::Failure;
use protocol::Reason;

/// Why something didn't work, and what to do.
pub(crate) fn why(failure: &Failure) -> String {
    let words = &w().settings;
    match failure {
        Failure::Unreachable => words.the_connection_was_lost_try.into(),
        Failure::Refused(Reason::HomeOffline) => words.the_home_computer_is_offline.into(),
        Failure::Refused(Reason::Wait { seconds }) => {
            fill(words.too_many_wrong_tries_wait, &[("value", &format!("{seconds} s"))])
        }
        Failure::Refused(Reason::LoginNeeded | Reason::FreshLoginNeeded) => words.your_login_ended_log_in.into(),
        Failure::Refused(Reason::NameLength { .. }) => words.that_name_is_too_long.into(),
        Failure::Refused(Reason::Failed { .. } | Reason::BadRequest | Reason::Unknown) => {
            words.something_went_wrong_try_again.into()
        }
        Failure::Refused(_) => reason_sentence(failure),
        _ => words.something_went_wrong_try_again.into(),
    }
}
