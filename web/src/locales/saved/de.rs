//! What a saved file says about itself.

use super::Saved;

pub const WORDS: Saved = Saved {
    camera_count: "{name} ({count})",
    camera_recap_text: "Der Tag in {home}, aufgenommen von {camera}.",
    recap_of: "{source} · Rückblick vom {date}",
    recap_text: "Der Tag in {home}. Kameras: {value}.",
    recording_text: "Aufgenommen von {camera} in {home}. Bewegung von {time} bis {time4} am {day}.",
    recording_title: "{camera} · {day}, {time}",
};
