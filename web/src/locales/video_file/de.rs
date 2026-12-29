//! Saving, sharing and deleting a video.

use super::VideoFile;

pub const WORDS: VideoFile = VideoFile {
    delete_failed: "⚠ Konnte nicht gelöscht werden: {error}. Versuche es noch einmal.",
    delete_question: "Dieses Video überall löschen? Das lässt sich nicht rückgängig machen.",
    delete_video: "Video von {time} löschen",
    deleted_the_video: "Video von {time} gelöscht.",
    deleting: "Wird gelöscht…",
    film_saved: "Der Film ist in deinen Downloads.",
    getting_the_video_ready: "Video wird vorbereitet: {value}\u{a0}%",
    getting_the_video_ready_start: "Video wird vorbereitet: 0\u{a0}%",
    look_in_your_downloads: "Schau in deinen Downloads nach.",
    picture_saved: "Das Bild ist in deinen Downloads.",
    preparing: "Wird vorbereitet…",
    ready_tap_share_now: "Fertig. Tippe auf „Jetzt teilen“.",
    ready_to_share: "Das Video ist bereit zum Teilen.",
    recap_share_title: "{name} {date}",
    save_after_recording: "Du kannst es speichern, sobald die Aufnahme fertig ist.",
    save_failed: "⚠ Konnte nicht gespeichert werden: {error}. Versuche es noch einmal.",
    save_video: "Video von {time} speichern",
    saving: "Wird gespeichert…",
    share: "Teilen",
    share_failed: "⚠ Konnte nicht geteilt werden: {error}. Versuche es noch einmal.",
    share_now: "Jetzt teilen",
    share_title: "{name} {date} {time}",
    share_video: "Video von {time} teilen",
};
