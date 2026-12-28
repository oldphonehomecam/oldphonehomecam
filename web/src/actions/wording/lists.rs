//! A list in words.

use crate::locales::{fill, w};

/// "a", "a and b", "a, b and c"
pub(crate) fn and(words: &[String]) -> String {
    match words {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => fill(
            w().shared.list_and,
            &[
                ("first", &rest.join(w().shared.list_separator)),
                ("and", &w().shared.and_),
                ("last", last),
            ],
        ),
    }
}
