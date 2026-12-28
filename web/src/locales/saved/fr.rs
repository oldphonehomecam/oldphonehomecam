//! What a saved file says about itself.

use super::Saved;

pub const WORDS: Saved = Saved {
    camera_count: "{name} ({count})",
    filmed_by_at_movement_from: "Filmé par {camera} à {home}. Mouvement de {time} à {time4} le {day}.",
    recap_of: "{source} · Résumé du {date}",
    recording_title: "{camera} · {day}, {time}",
    the_day_at_cameras: "La journée à {home}. Caméras\u{a0}: {value}.",
    the_day_at_filmed_by: "La journée à {home}, filmée par {camera}.",
};
