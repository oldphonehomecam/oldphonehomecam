//! Why a video can't be shown, saved or shared, in the reader's language.

use crate::actions::wording::reasons::reason;
use crate::locales::{fill, w};
use crate::models::video_problem::VideoProblem;

/// Why, as the end of "Couldn't save: …"; `camera`: the name of the one that made it.
pub(crate) fn video_reason(problem: &VideoProblem, camera: &str) -> String {
    match problem {
        VideoProblem::Gone => w().reasons.video_gone,
        VideoProblem::HomeOffline => w().reasons.video_at_home,
        VideoProblem::CameraOffline => return fill(w().view.kept_on_offline_camera, &[("name", &camera)]),
        VideoProblem::BufferFull => w().errors.player_no_room_for_more_video,
        VideoProblem::MissingMediaSource => w().errors.player_this_browser_cannot_play_video,
        VideoProblem::MissingSourceBuffer => w().errors.player_no_addsourcebuffer,
        VideoProblem::UnsupportedCodec => w().view.unknown_codec,
        VideoProblem::Other(problem) => return reason(problem),
    }
    .into()
}
