//! How many videos, and what was seen in one, in words.

use crate::locales::{fill, w};
use domain::Recording;

/// What was recognised in a recording: "Pet", "Person, pet"; empty: nothing, or nobody looked.
pub(crate) fn seen_words(p: &Recording, in_sentence: bool) -> String {
    use domain::Subject;
    p.recognition
        .iter()
        .flat_map(|r| &r.sightings)
        .enumerate()
        .map(|(i, seen)| match (seen.subject, in_sentence || i > 0) {
            (Subject::Person, false) => w().day.seen_person,
            (Subject::Person, true) => w().day.seen_person_inline,
            (Subject::Pet, false) => w().day.seen_pet,
            (Subject::Pet, true) => w().day.seen_pet_inline,
            (Subject::Bird, false) => w().day.seen_bird,
            (Subject::Bird, true) => w().day.seen_bird_inline,
            (Subject::Vehicle, false) => w().day.seen_vehicle,
            (Subject::Vehicle, true) => w().day.seen_vehicle_inline,
            (Subject::Other, false) => w().day.seen_other,
            (Subject::Other, true) => w().day.seen_other_inline,
        })
        .collect::<Vec<_>>()
        .join(w().shared.list_separator)
}

pub(crate) fn videos(n: usize, in_sentence: bool) -> String {
    if n == 0 {
        return if in_sentence {
            w().day.videos_zero_inline
        } else {
            w().day.videos_zero
        }
        .into();
    }
    let template = if crate::locales::lang().one(n as i64) {
        w().day.videos_one
    } else {
        w().day.videos_other
    };
    fill(template, &[("n", &n)])
}
