//! Saving, sharing and deleting a video.

use super::VideoFile;

pub const WORDS: VideoFile = VideoFile {
    delete_failed: "⚠ Suppression impossible\u{a0}: {error}. Réessayez.",
    delete_question: "Supprimer cette vidéo partout\u{a0}? Cette action est irréversible.",
    delete_video: "Supprimer la vidéo de {time}",
    deleted_the_video: "Vidéo de {time} supprimée.",
    deleting: "Suppression…",
    film_saved: "Le film est dans vos téléchargements.",
    getting_the_video_ready: "Préparation de la vidéo\u{a0}: {value}\u{a0}%",
    getting_the_video_ready_start: "Préparation de la vidéo\u{a0}: 0\u{a0}%",
    look_in_your_downloads: "Ouvrez vos téléchargements.",
    picture_saved: "L’image est dans vos téléchargements.",
    preparing: "Préparation…",
    ready_tap_share_now: "C’est prêt. Appuyez sur «\u{a0}Partager maintenant\u{a0}».",
    ready_to_share: "La vidéo est prête à être partagée.",
    recap_share_title: "{name} {date}",
    save_after_recording: "Vous pourrez l’enregistrer quand la vidéo sera terminée.",
    save_failed: "⚠ Enregistrement impossible\u{a0}: {error}. Réessayez.",
    save_video: "Enregistrer la vidéo de {time}",
    saving: "Enregistrement…",
    share: "Partager",
    share_failed: "⚠ Partage impossible\u{a0}: {error}. Réessayez.",
    share_now: "Partager maintenant",
    share_title: "{name} {date} {time}",
    share_video: "Partager la vidéo de {time}",
};
