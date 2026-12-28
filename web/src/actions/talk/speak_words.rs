//! Why a camera didn't play what was said, as it answers (in English: it travels).

use crate::models::sound::SpeakError;
use protocol::voice::BUSY;

impl SpeakError {
    pub fn wire_text(self) -> String {
        use crate::locales::en::WORDS;
        match self {
            Self::Busy => BUSY,
            Self::NeedsTap => WORDS.talk.sound_its_page_needs_a_tap,
            Self::Browser => WORDS.talk.sound_its_browser_couldnt_play_it,
        }
        .into()
    }
}
