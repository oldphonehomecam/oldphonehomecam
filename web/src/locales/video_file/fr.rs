//! Saving, sharing and deleting a video.

use super::VideoFile;

pub const WORDS: VideoFile = VideoFile {
    delete_failed: "⚠ Suppression impossible\u{a0}: {error}. Réessayez.",
    delete_this_video_everywhere_it: "Supprimer cette vidéo partout\u{a0}? Cette action est irréversible.",
    delete_video: "Supprimer la vidéo de {time}",
    deleted_the_video: "Vidéo de {time} supprimée.",
    deleting: "Suppression…",
    getting_the_video_ready: "Préparation de la vidéo\u{a0}: {value}\u{a0}%",
    getting_the_video_ready_0: "Préparation de la vidéo\u{a0}: 0\u{a0}%",
    look_in_your_downloads: "Ouvrez vos téléchargements.",
    make_file_sentence: "Impossible de créer le fichier.",
    preparing: "Préparation…",
    ready_tap_share_now: "C’est prêt. Appuyez sur «\u{a0}Partager maintenant\u{a0}».",
    recap_share_title: "{name} {date}",
    save_failed: "⚠ Enregistrement impossible\u{a0}: {error}. Réessayez.",
    save_video: "Enregistrer la vidéo de {time}",
    saving: "Enregistrement…",
    share: "Partager",
    share_failed: "⚠ Partage impossible\u{a0}: {error}. Réessayez.",
    share_now: "Partager maintenant",
    share_title: "{name} {date} {time}",
    share_video: "Partager la vidéo de {time}",
    the_file_couldnt_be_made: "impossible de créer le fichier",
    the_film_is_in_your: "Le film est dans vos téléchargements.",
    the_picture_is_in_your: "L’image est dans vos téléchargements.",
    the_video_is_ready_to: "La vidéo est prête à être partagée.",
    you_can_save_it_when: "Vous pourrez l’enregistrer quand la vidéo sera terminée.",
};
