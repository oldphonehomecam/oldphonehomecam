//! What the model found, in the home's words.

use domain::{Sighting, Subject};

/// fainter than this isn't worth saying (measured on a home's pictures, 2026-12-26)
pub const SURE: f32 = 0.2;

/// The model's name for a thing (its place in the COCO list), as we say it. The four-legged ones
/// are all pets: a cat seen from behind is a "dog", a "sheep" or a "bear" to it.
pub(crate) const fn subject(class: usize) -> Option<Subject> {
    match class {
        0 => Some(Subject::Person),
        1 | 2 | 3 | 5 | 7 => Some(Subject::Vehicle),
        14 => Some(Subject::Bird),
        15..=23 | 77 => Some(Subject::Pet),
        _ => None,
    }
}

/// The surest of each kind, the surest first.
pub(crate) fn best(found: impl IntoIterator<Item = Sighting>) -> Vec<Sighting> {
    let mut out: Vec<Sighting> = vec![];
    for s in found {
        match out.iter_mut().find(|o| o.subject == s.subject) {
            Some(o) if o.sure < s.sure => *o = s,
            Some(_) => {}
            None => out.push(s),
        }
    }
    out.sort_by(|a, b| b.sure.total_cmp(&a.sure));
    out
}
