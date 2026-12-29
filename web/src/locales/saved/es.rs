//! What a saved file says about itself.

use super::Saved;

pub const WORDS: Saved = Saved {
    camera_count: "{name} ({count})",
    camera_recap_text: "El día en {home}, grabado por {camera}.",
    recap_of: "{source} · Resumen del {date}",
    recap_text: "El día en {home}. Cámaras: {value}.",
    recording_text: "Grabado por {camera} en {home}. Movimiento de {time} a {time4} el {day}.",
    recording_title: "{camera} · {day}, {time}",
};
