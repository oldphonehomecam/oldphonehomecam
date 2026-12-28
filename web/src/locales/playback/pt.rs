//! The controls over a video.

use super::Playback;

pub const WORDS: Playback = Playback {
    playback_10_s: "10 s ›",
    playback_10_s_2: "‹ 10 s",
    back_10_seconds: "Voltar 10 segundos",
    forward_10_seconds: "Avançar 10 segundos",
    full_screen: "Tela cheia",
    pause: "Pausar",
    play: "Reproduzir",
    position: "{elapsed} / {total}",
    where_in_the_video: "Posição no vídeo",
};
