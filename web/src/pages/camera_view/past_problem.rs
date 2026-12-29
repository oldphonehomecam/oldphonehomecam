//! What the picture says of a video that doesn't play.

use crate::actions::wording::reasons::sentence;
use crate::actions::wording::video_reasons::video_reason;
use crate::locales::{fill, w};
use crate::models::failure::Failure;
use crate::models::stage::{Note, note};
use crate::models::video_problem::VideoProblem;
use crate::pages::camera_view::blocked::lost_connection;

/// A video's problem, on the picture.
pub(crate) fn past_error(error: &VideoProblem, name: &str) -> Note {
    let unsupported = || note(w().view.browser_cant_play_video, w().view.cant_play_video_hint, false);
    let missing = || note(w().view.browser_cant_play_videos, w().view.latest_browser_hint, false);
    let failed = |line| note(w().view.this_video_didnt_play, line, true);
    match error {
        VideoProblem::Gone => note(w().view.this_video_is_gone, w().view.deleted_for_room, false),
        VideoProblem::HomeOffline => note(
            w().view.video_on_home_computer,
            w().view.plays_when_computer_back,
            false,
        ),
        VideoProblem::CameraOffline => note(
            fill(w().view.this_video_is_on, &[("name", &name)]),
            fill(w().view.plays_when_camera_back, &[("name", &name)]),
            false,
        ),
        VideoProblem::Other(Failure::MissingPiece) => {
            note(w().view.video_part_missing, w().view.the_connection_may_be_slow, true)
        }
        VideoProblem::Other(Failure::Unreachable) => lost_connection(w().view.plays_when_connected),
        VideoProblem::MissingMediaSource => missing(),
        VideoProblem::UnsupportedCodec => unsupported(),
        VideoProblem::MissingSourceBuffer | VideoProblem::BufferFull | VideoProblem::Other(_) => {
            failed(sentence(&video_reason(error, name)))
        }
    }
}
