//! Saving, sharing and deleting a video.

use super::VideoFile;

pub const WORDS: VideoFile = VideoFile {
    delete_failed: "⚠ No se pudo eliminar: {error}. Intenta de nuevo.",
    delete_this_video_everywhere_it: "¿Eliminar este video de todas partes? No se puede deshacer.",
    delete_video: "Eliminar el video de {time}",
    deleted_the_video: "Se eliminó el video de {time}.",
    deleting: "Eliminando…",
    getting_the_video_ready: "Preparando el video: {value}%",
    getting_the_video_ready_0: "Preparando el video: 0%",
    look_in_your_downloads: "Busca en tus descargas.",
    make_file_sentence: "No se pudo crear el archivo.",
    preparing: "Preparando…",
    ready_tap_share_now: "Listo. Toca Compartir ahora.",
    recap_share_title: "{name} {date}",
    save_failed: "⚠ No se pudo guardar: {error}. Intenta de nuevo.",
    save_video: "Guardar el video de {time}",
    saving: "Guardando…",
    share: "Compartir",
    share_failed: "⚠ No se pudo compartir: {error}. Intenta de nuevo.",
    share_now: "Compartir ahora",
    share_title: "{name} {date} {time}",
    share_video: "Compartir el video de {time}",
    the_file_couldnt_be_made: "no se pudo crear el archivo",
    the_film_is_in_your: "La película está en tus descargas.",
    the_picture_is_in_your: "La foto está en tus descargas.",
    the_video_is_ready_to: "El video está listo para compartir.",
    you_can_save_it_when: "Puedes guardarlo cuando termine de grabar.",
};
