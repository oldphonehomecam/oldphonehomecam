//! The controls over a video.

use super::Playback;

pub const WORDS: Playback = Playback {
    playback_10_s: "10\u{a0}s ›",
    playback_10_s_2: "‹ 10\u{a0}s",
    back_10_seconds: "10 Sekunden zurück",
    forward_10_seconds: "10 Sekunden vor",
    full_screen: "Vollbild",
    pause: "Pause",
    play: "Abspielen",
    position: "{elapsed} / {total}",
    where_in_the_video: "Stelle im Video",
};
