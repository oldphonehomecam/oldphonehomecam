//! What a saved file says about itself.

use super::Saved;

pub const WORDS: Saved = Saved {
    camera_count: "{name} ({count})",
    filmed_by_at_movement_from: "Grabado por {camera} en {home}. Movimiento de {time} a {time4} el {day}.",
    recap_of: "{source} · Resumen del {date}",
    recording_title: "{camera} · {day}, {time}",
    the_day_at_cameras: "El día en {home}. Cámaras: {value}.",
    the_day_at_filmed_by: "El día en {home}, grabado por {camera}.",
};
