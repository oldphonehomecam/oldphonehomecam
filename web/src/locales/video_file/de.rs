//! Saving, sharing and deleting a video.

use super::VideoFile;

pub const WORDS: VideoFile = VideoFile {
    delete_failed: "⚠ Konnte nicht gelöscht werden: {error}. Versuche es noch einmal.",
    delete_this_video_everywhere_it: "Dieses Video überall löschen? Das lässt sich nicht rückgängig machen.",
    delete_video: "Video von {time} löschen",
    deleted_the_video: "Video von {time} gelöscht.",
    deleting: "Wird gelöscht…",
    getting_the_video_ready: "Video wird vorbereitet: {value}\u{a0}%",
    getting_the_video_ready_0: "Video wird vorbereitet: 0\u{a0}%",
    look_in_your_downloads: "Schau in deinen Downloads nach.",
    make_file_sentence: "Die Datei konnte nicht erstellt werden.",
    preparing: "Wird vorbereitet…",
    ready_tap_share_now: "Fertig. Tippe auf „Jetzt teilen“.",
    recap_share_title: "{name} {date}",
    save_failed: "⚠ Konnte nicht gespeichert werden: {error}. Versuche es noch einmal.",
    save_video: "Video von {time} speichern",
    saving: "Wird gespeichert…",
    share: "Teilen",
    share_failed: "⚠ Konnte nicht geteilt werden: {error}. Versuche es noch einmal.",
    share_now: "Jetzt teilen",
    share_title: "{name} {date} {time}",
    share_video: "Video von {time} teilen",
    the_file_couldnt_be_made: "die Datei konnte nicht erstellt werden",
    the_film_is_in_your: "Der Film ist in deinen Downloads.",
    the_picture_is_in_your: "Das Bild ist in deinen Downloads.",
    the_video_is_ready_to: "Das Video ist bereit zum Teilen.",
    you_can_save_it_when: "Du kannst es speichern, sobald die Aufnahme fertig ist.",
};
