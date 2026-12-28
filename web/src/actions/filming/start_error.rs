//! Why the camera didn't start.

use crate::locales::w;

/// What [`start_filming`] says when this browser already runs a camera in another tab.
pub enum StartError {
    OtherTab,
    Detail(String),
}

impl StartError {
    pub fn words(self) -> String {
        match self {
            Self::OtherTab => w().camera.stopped_in_another_tab.into(),
            Self::Detail(detail) => detail,
        }
    }
}

impl From<String> for StartError {
    fn from(detail: String) -> Self {
        Self::Detail(detail)
    }
}
