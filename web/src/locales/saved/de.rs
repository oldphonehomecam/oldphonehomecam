//! What a saved file says about itself.

use super::Saved;

pub const WORDS: Saved = Saved {
    camera_count: "{name} ({count})",
    filmed_by_at_movement_from: "Aufgenommen von {camera} in {home}. Bewegung von {time} bis {time4} am {day}.",
    recap_of: "{source} · Rückblick vom {date}",
    recording_title: "{camera} · {day}, {time}",
    the_day_at_cameras: "Der Tag in {home}. Kameras: {value}.",
    the_day_at_filmed_by: "Der Tag in {home}, aufgenommen von {camera}.",
};
