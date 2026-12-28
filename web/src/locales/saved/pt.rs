//! What a saved file says about itself.

use super::Saved;

pub const WORDS: Saved = Saved {
    camera_count: "{name} ({count})",
    filmed_by_at_movement_from: "Gravado por {camera} em {home}. Movimento das {time} às {time4}, {day}.",
    recap_of: "{source} · Resumo de {date}",
    recording_title: "{camera} · {day}, {time}",
    the_day_at_cameras: "O dia em {home}. Câmeras: {value}.",
    the_day_at_filmed_by: "O dia em {home}, gravado por {camera}.",
};
