//! Saving, sharing and deleting a video.

use super::VideoFile;

pub const WORDS: VideoFile = VideoFile {
    delete_failed: "⚠ Não foi possível apagar: {error}. Tente de novo.",
    delete_question: "Apagar este vídeo de todos os lugares? Isso não pode ser desfeito.",
    delete_video: "Apagar o vídeo das {time}",
    deleted_the_video: "Vídeo das {time} apagado.",
    deleting: "Apagando…",
    film_saved: "O filme está nos seus downloads.",
    getting_the_video_ready: "Preparando o vídeo: {value}%",
    getting_the_video_ready_start: "Preparando o vídeo: 0%",
    look_in_your_downloads: "Veja nos seus downloads.",
    picture_saved: "A foto está nos seus downloads.",
    preparing: "Preparando…",
    ready_tap_share_now: "Pronto. Toque em Compartilhar agora.",
    ready_to_share: "O vídeo já pode ser compartilhado.",
    recap_share_title: "{name} {date}",
    save_after_recording: "Você pode salvar quando a gravação terminar.",
    save_failed: "⚠ Não foi possível salvar: {error}. Tente de novo.",
    save_video: "Salvar o vídeo das {time}",
    saving: "Salvando…",
    share: "Compartilhar",
    share_failed: "⚠ Não foi possível compartilhar: {error}. Tente de novo.",
    share_now: "Compartilhar agora",
    share_title: "{name} {date} {time}",
    share_video: "Compartilhar o vídeo das {time}",
};
