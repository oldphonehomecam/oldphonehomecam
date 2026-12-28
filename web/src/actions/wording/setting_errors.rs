//! Why a setting or a login's change didn't work, in a sentence of ours.

use crate::locales::{fill, w};

/// Why something didn't work, in a sentence of ours: a server's own words may be anything, and may
/// speak of plans where that can't be said.
pub(crate) fn why(e: &str) -> String {
    let l = e.to_lowercase();
    if cut_off(e) {
        w().settings.the_connection_was_lost_try.into()
    } else if l.contains("offline") {
        w().settings.the_home_computer_is_offline.into()
    } else if let Some(s) = l.split_once("wait ").filter(|_| l.contains("too many")).map(|x| x.1) {
        fill(
            w().settings.too_many_wrong_tries_wait,
            &[("value", &s.trim_end_matches('.'))],
        )
    } else if l.contains("owner password") || l.contains("owner login") || l.contains("log in") {
        w().settings.your_login_ended_log_in.into()
    } else if l.contains("plan") {
        w().settings.this_account_cant_do_that.into()
    } else if l.contains("1 to 80") {
        w().settings.that_name_is_too_long.into()
    } else {
        w().settings.something_went_wrong_try_again.into()
    }
}

/// No answer came, so it may have been done all the same.
pub(crate) fn cut_off(e: &str) -> bool {
    let l = e.to_lowercase();
    l == "disconnected" || l.contains("fetch") || l.contains("network")
}
