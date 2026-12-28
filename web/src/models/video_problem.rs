//! Why a video can't be shown, saved or shared.

pub(crate) enum VideoProblem {
    Gone,
    HomeOffline,
    CameraOffline,
    MissingPiece,
    MakeFile,
    BufferFull,
    Disconnected,
    MissingMediaSource,
    MissingSourceBuffer,
    UnsupportedCodec,
    Other(String),
}

impl From<String> for VideoProblem {
    fn from(detail: String) -> Self {
        // Compatibility with server and browser diagnostics that have no structured code.
        if detail.contains("no video") {
            Self::Gone
        } else if detail.contains("home computer is offline") {
            Self::HomeOffline
        } else if detail.contains("camera, which is offline") {
            Self::CameraOffline
        } else if detail.contains("did not arrive") {
            Self::MissingPiece
        } else if detail.contains("cannot make") {
            Self::MakeFile
        } else if detail == "disconnected" {
            Self::Disconnected
        } else {
            Self::Other(detail)
        }
    }
}

impl From<&str> for VideoProblem {
    fn from(detail: &str) -> Self {
        detail.to_string().into()
    }
}
