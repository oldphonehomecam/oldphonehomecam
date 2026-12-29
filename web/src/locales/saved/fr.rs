//! What a saved file says about itself.

use super::Saved;

pub const WORDS: Saved = Saved {
    camera_count: "{name} ({count})",
    camera_recap_text: "La journée à {home}, filmée par {camera}.",
    recap_of: "{source} · Résumé du {date}",
    recap_text: "La journée à {home}. Caméras\u{a0}: {value}.",
    recording_text: "Filmé par {camera} à {home}. Mouvement de {time} à {time4} le {day}.",
    recording_title: "{camera} · {day}, {time}",
};
