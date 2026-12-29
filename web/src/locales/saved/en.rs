//! What a saved file says about itself.

use super::Saved;

pub const WORDS: Saved = Saved {
    camera_count: "{name} ({count})",
    camera_recap_text: "The day at {home}, filmed by {camera}.",
    recap_of: "{source} · Recap of {date}",
    recap_text: "The day at {home}. Cameras: {value}.",
    recording_text: "Filmed by {camera} at {home}. Movement from {time} to {time4} on {day}.",
    recording_title: "{camera} · {day}, {time}",
};
