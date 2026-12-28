//! Why a video can't be shown, saved or shared.

use crate::models::failure::Failure;
use protocol::Reason;

pub(crate) enum VideoProblem {
    Gone,
    HomeOffline,
    CameraOffline,
    BufferFull,
    MissingMediaSource,
    MissingSourceBuffer,
    UnsupportedCodec,
    Other(Failure),
}

impl From<Failure> for VideoProblem {
    fn from(failure: Failure) -> Self {
        match failure {
            Failure::Refused(Reason::VideoGone) => Self::Gone,
            Failure::Refused(Reason::VideoAtHome | Reason::HomeOffline) => Self::HomeOffline,
            Failure::Refused(Reason::VideoOnCamera | Reason::CameraOffline) => Self::CameraOffline,
            other => Self::Other(other),
        }
    }
}
