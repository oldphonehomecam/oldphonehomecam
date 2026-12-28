//! What a saved file says about itself.

use super::Saved;

pub const WORDS: Saved = Saved {
    camera_count: "{name} ({count})",
    filmed_by_at_movement_from: "Filmed by {camera} at {home}. Movement from {time} to {time4} on {day}.",
    recap_of: "{source} · Recap of {date}",
    recording_title: "{camera} · {day}, {time}",
    the_day_at_cameras: "The day at {home}. Cameras: {value}.",
    the_day_at_filmed_by: "The day at {home}, filmed by {camera}.",
};
