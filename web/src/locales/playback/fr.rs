//! The controls over a video.

use super::Playback;

pub const WORDS: Playback = Playback {
    back_10_s: "‹ 10\u{a0}s",
    back_10_seconds: "Reculer de 10 secondes",
    forward_10_s: "10\u{a0}s ›",
    forward_10_seconds: "Avancer de 10 secondes",
    full_screen: "Plein écran",
    pause: "Pause",
    play: "Lire",
    position: "{elapsed} / {total}",
    where_in_the_video: "Position dans la vidéo",
};
