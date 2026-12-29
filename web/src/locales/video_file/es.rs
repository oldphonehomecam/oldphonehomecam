//! Saving, sharing and deleting a video.

use super::VideoFile;

pub const WORDS: VideoFile = VideoFile {
    delete_failed: "⚠ No se pudo eliminar: {error}. Intenta de nuevo.",
    delete_question: "¿Eliminar este video de todas partes? No se puede deshacer.",
    delete_video: "Eliminar el video de {time}",
    deleted_the_video: "Se eliminó el video de {time}.",
    deleting: "Eliminando…",
    film_saved: "La película está en tus descargas.",
    getting_the_video_ready: "Preparando el video: {value}%",
    getting_the_video_ready_start: "Preparando el video: 0%",
    look_in_your_downloads: "Busca en tus descargas.",
    picture_saved: "La foto está en tus descargas.",
    preparing: "Preparando…",
    ready_tap_share_now: "Listo. Toca Compartir ahora.",
    ready_to_share: "El video está listo para compartir.",
    recap_share_title: "{name} {date}",
    save_after_recording: "Puedes guardarlo cuando termine de grabar.",
    save_failed: "⚠ No se pudo guardar: {error}. Intenta de nuevo.",
    save_video: "Guardar el video de {time}",
    saving: "Guardando…",
    share: "Compartir",
    share_failed: "⚠ No se pudo compartir: {error}. Intenta de nuevo.",
    share_now: "Compartir ahora",
    share_title: "{name} {date} {time}",
    share_video: "Compartir el video de {time}",
};
