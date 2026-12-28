//! What the connection and the player call a problem, as the video's.

use crate::adapters::player::open::{AppendError, OpenError};
use crate::adapters::store::fetch::FetchError;
use crate::locales::w;
use crate::models::video_problem::VideoProblem;

impl From<FetchError> for VideoProblem {
    fn from(error: FetchError) -> Self {
        match error {
            FetchError::Reply(detail) => detail.into(),
            FetchError::MissingPiece => Self::MissingPiece,
        }
    }
}

impl From<OpenError> for VideoProblem {
    fn from(error: OpenError) -> Self {
        match error {
            OpenError::MissingMediaSource => Self::MissingMediaSource,
            OpenError::MissingSourceBuffer => Self::MissingSourceBuffer,
            OpenError::UnsupportedCodec => Self::UnsupportedCodec,
            OpenError::Other(detail) => detail.into(),
        }
    }
}

impl From<AppendError> for VideoProblem {
    fn from(error: AppendError) -> Self {
        match error {
            AppendError::Full => Self::BufferFull,
            AppendError::Browser(detail) => detail.into(),
        }
    }
}

impl From<FetchError> for String {
    fn from(error: FetchError) -> Self {
        match error {
            FetchError::Reply(detail) => detail,
            FetchError::MissingPiece => w().errors.client_the_piece_did_not_arrive.into(),
        }
    }
}
