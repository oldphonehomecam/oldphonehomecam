//! The controls over a video.

use super::Playback;

pub const WORDS: Playback = Playback {
    playback_10_s: "10 s ›",
    playback_10_s_2: "‹ 10 s",
    back_10_seconds: "Retroceder 10 segundos",
    forward_10_seconds: "Avanzar 10 segundos",
    full_screen: "Pantalla completa",
    pause: "Pausar",
    play: "Reproducir",
    position: "{elapsed} / {total}",
    where_in_the_video: "Posición en el video",
};
