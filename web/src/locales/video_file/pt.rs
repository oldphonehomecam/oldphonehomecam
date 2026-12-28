//! Saving, sharing and deleting a video.

use super::VideoFile;

pub const WORDS: VideoFile = VideoFile {
    delete_failed: "⚠ Não foi possível apagar: {error}. Tente de novo.",
    delete_this_video_everywhere_it: "Apagar este vídeo de todos os lugares? Isso não pode ser desfeito.",
    delete_video: "Apagar o vídeo das {time}",
    deleted_the_video: "Vídeo das {time} apagado.",
    deleting: "Apagando…",
    getting_the_video_ready: "Preparando o vídeo: {value}%",
    getting_the_video_ready_0: "Preparando o vídeo: 0%",
    look_in_your_downloads: "Veja nos seus downloads.",
    make_file_sentence: "Não foi possível criar o arquivo.",
    preparing: "Preparando…",
    ready_tap_share_now: "Pronto. Toque em Compartilhar agora.",
    recap_share_title: "{name} {date}",
    save_failed: "⚠ Não foi possível salvar: {error}. Tente de novo.",
    save_video: "Salvar o vídeo das {time}",
    saving: "Salvando…",
    share: "Compartilhar",
    share_failed: "⚠ Não foi possível compartilhar: {error}. Tente de novo.",
    share_now: "Compartilhar agora",
    share_title: "{name} {date} {time}",
    share_video: "Compartilhar o vídeo das {time}",
    the_file_couldnt_be_made: "não foi possível criar o arquivo",
    the_film_is_in_your: "O filme está nos seus downloads.",
    the_picture_is_in_your: "A foto está nos seus downloads.",
    the_video_is_ready_to: "O vídeo já pode ser compartilhado.",
    you_can_save_it_when: "Você pode salvar quando a gravação terminar.",
};
