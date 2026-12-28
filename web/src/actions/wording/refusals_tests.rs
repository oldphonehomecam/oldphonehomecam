//! Every reason has whole words in every language.

use crate::actions::wording::refusals::refusal;
use crate::locales::{de, en, es, fr, pt};
use protocol::Reason;

#[test]
fn fills_every_detail_in_every_language() {
    let detailed = [
        (Reason::failed("disk"), "disk"),
        (Reason::Wait { seconds: 8 }, "8"),
        (Reason::PasswordLength, "256"),
        (Reason::NameLength { most: 80 }, "80"),
        (Reason::TooManyCameras { most: 16 }, "16"),
        (Reason::HomeOffline, ""),
        (Reason::failed(""), ""),
    ];
    for words in [&en::WORDS, &pt::WORDS, &es::WORDS, &fr::WORDS, &de::WORDS] {
        for (reason, detail) in &detailed {
            let text = refusal(reason, words);
            assert!(
                !text.is_empty() && text.contains(detail) && !text.contains('{'),
                "{text}"
            );
        }
    }
}
