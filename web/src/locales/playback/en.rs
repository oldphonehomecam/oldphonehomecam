//! The controls over a video.

use super::Playback;

pub const WORDS: Playback = Playback {
    playback_10_s: "10 s ›",
    playback_10_s_2: "‹ 10 s",
    back_10_seconds: "Back 10 seconds",
    forward_10_seconds: "Forward 10 seconds",
    full_screen: "Full screen",
    pause: "Pause",
    play: "Play",
    position: "{elapsed} / {total}",
    where_in_the_video: "Where in the video",
};
