//! Why something didn't work, in the reader's language, and a plan's name.

use crate::locales::{fill, w};
use crate::models::account_info::AccountInfo;

impl AccountInfo {
    pub(crate) fn plan_title(&self) -> &'static str {
        match self.plan.as_str() {
            "plus" => w().watch.plus,
            "basic" => w().watch.basic,
            "read_only" => w().watch.read_only,
            _ => w().watch.free,
        }
    }
}

/// A reply's error, as the end of "Couldn't approve: …".
pub(crate) fn reason(e: &str) -> String {
    reason_words(e, false)
}

pub(crate) fn reason_sentence(e: &str) -> String {
    fill(w().errors.sentence, &[("error", &reason_words(e, true))])
}

pub(crate) fn reason_words(e: &str, sentence: bool) -> String {
    // Older other computers send diagnostic text rather than structured error codes.
    let l = e.to_lowercase();
    if e == protocol::voice::BUSY {
        w().talk.already_playing.into()
    } else if e == crate::locales::en::WORDS.talk.sound_its_page_needs_a_tap {
        w().talk.sound_its_page_needs_a_tap.into()
    } else if e == crate::locales::en::WORDS.talk.sound_its_browser_couldnt_play_it {
        w().talk.sound_its_browser_couldnt_play_it.into()
    } else if l.contains("offline") && (l.contains("computer") || l.contains("home")) {
        if sentence {
            w().errors.home_offline
        } else {
            w().watch.the_home_is_offline
        }
        .into()
    } else if l == "disconnected" {
        if sentence {
            w().errors.connection_lost
        } else {
            w().watch.the_connection_was_lost
        }
        .into()
    } else if l.contains("owner password") || l.contains("owner login") || l.contains("log in") {
        if sentence {
            w().errors.owner_ended
        } else {
            w().watch.your_owner_login_has_ended
        }
        .into()
    } else {
        // Preserve the existing display of raw browser and other computer diagnostics.
        let mut c = e.trim_end_matches('.').chars();
        let Some(first) = c.next() else { return String::new() };
        if sentence {
            first.to_uppercase().chain(c).collect()
        } else {
            first.to_lowercase().chain(c).collect()
        }
    }
}
