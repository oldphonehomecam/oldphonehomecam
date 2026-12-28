//! Why something didn't work, in the reader's language, and a plan's name.

use crate::actions::wording::refusals::refusal;
use crate::locales::{fill, w};
use crate::models::account_info::AccountInfo;
use crate::models::failure::Failure;
use protocol::answers::Plan;

impl AccountInfo {
    pub(crate) fn plan_title(&self) -> &'static str {
        match self.plan {
            Some(Plan::Plus) => w().watch.plus,
            Some(Plan::Basic) => w().watch.basic,
            Some(Plan::ReadOnly) => w().watch.read_only,
            Some(Plan::Free) | None => w().watch.free,
        }
    }
}

/// Why, as the end of "Couldn't approve: …".
pub(crate) fn reason(failure: &Failure) -> String {
    let words = &w().errors;
    match failure {
        Failure::Refused(reason) => return refusal(reason, w()),
        Failure::Http(status) => return fill(words.http, &[("status", status)]),
        Failure::Browser(text) => return text.trim_end_matches('.').into(),
        Failure::NoEncoder { width, height } => return fill(words.no_encoder, &[("w", width), ("h", height)]),
        Failure::Unreadable(_) => w().reasons.other_version,
        Failure::Unreachable => words.unreachable,
        Failure::MissingPiece => words.missing_piece,
        Failure::NoRoom => words.no_room,
        Failure::NoFile => words.no_file,
        Failure::NoVideo => words.no_video,
        Failure::OtherTab => words.other_tab,
        Failure::NoKeyDatabase => words.no_key_database,
        Failure::CannotShare => words.cannot_share,
        Failure::Cancelled => words.cancelled,
    }
    .into()
}

/// The same, as a sentence of its own.
pub(crate) fn reason_sentence(failure: &Failure) -> String {
    sentence(&reason(failure))
}

pub(crate) fn sentence(words: &str) -> String {
    let mut letters = words.chars();
    let first = letters.next().into_iter().flat_map(char::to_uppercase);
    first.chain(letters).chain(['.']).collect()
}
