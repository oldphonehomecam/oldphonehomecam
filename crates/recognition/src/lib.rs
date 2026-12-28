//! What moved: a person, a pet, a bird or a vehicle (docs/ARCHITECTURE.md, Recognising what
//! moved). A small model looks only at the part of a picture that the detector saw moving, and
//! what it finds counts only where something moved: someone asleep on the sofa isn't why the
//! curtain was recorded. Here: a picture in, labels out. The program is `bin/homecamd-recognition.rs`.

pub mod model;
mod picture;

use domain::{Sighting, Subject};

pub use picture::Picture;

/// fainter than this isn't worth saying (measured on a home's pictures, 2026-12-26)
pub const SURE: f32 = 0.2;
/// at most this many parts of a picture are looked at, the largest first
const PARTS: usize = 2;
/// a part is at least this wide, pixels of the picture, with this much room around what moved
const LEAST: f32 = 256.0;
const ROOM: f32 = 1.5;
/// boxes closer than this are one part, pixels
const NEAR: f32 = 60.0;

/// x0, y0, x1, y1
pub type Area = [f32; 4];

/// The model's name for a thing (its place in the COCO list), as we say it. The four-legged ones
/// are all pets: a cat seen from behind is a "dog", a "sheep" or a "bear" to it.
const fn subject(class: usize) -> Option<Subject> {
    match class {
        0 => Some(Subject::Person),
        1 | 2 | 3 | 5 | 7 => Some(Subject::Vehicle),
        14 => Some(Subject::Bird),
        15..=23 | 77 => Some(Subject::Pet),
        _ => None,
    }
}

/// The parts of a `w`×`h` picture where something moved, as squares with room around: `boxes`
/// (fractions of it) near each other together, the largest first.
pub fn parts(boxes: &[Area], w: f32, h: f32) -> Vec<Area> {
    let mut groups: Vec<Area> = boxes.iter().map(|b| [b[0] * w, b[1] * h, b[2] * w, b[3] * h]).collect();
    let near = |a: &Area, b: &Area| a[0] - NEAR < b[2] && b[0] - NEAR < a[2] && a[1] - NEAR < b[3] && b[1] - NEAR < a[3];
    while let Some((i, k)) = (0..groups.len()).flat_map(|i| (i + 1..groups.len()).map(move |k| (i, k))).find(|&(i, k)| near(&groups[i], &groups[k])) {
        let b = groups.swap_remove(k);
        let a = &mut groups[i];
        *a = [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])];
    }
    let size = |b: &Area| (b[2] - b[0]) * (b[3] - b[1]);
    groups.sort_by(|a, b| size(b).total_cmp(&size(a)));
    groups
        .iter()
        .take(PARTS)
        .map(|b| {
            let side = ((b[2] - b[0]).max(b[3] - b[1]) * ROOM).max(LEAST);
            let (pw, ph) = (side.min(w), side.min(h));
            let x = (f32::midpoint(b[0], b[2]) - pw / 2.0).clamp(0.0, w - pw);
            let y = (f32::midpoint(b[1], b[3]) - ph / 2.0).clamp(0.0, h - ph);
            [x, y, x + pw, y + ph]
        })
        .collect()
}

/// What was found at `found` is what moved in one of `boxes`: they cover a good part of the
/// smaller one.
fn moved(found: &Area, boxes: &[Area]) -> bool {
    let size = |b: &Area| ((b[2] - b[0]) * (b[3] - b[1])).max(1e-6);
    boxes.iter().any(|m| {
        let (w, h) = (found[2].min(m[2]) - found[0].max(m[0]), found[3].min(m[3]) - found[1].max(m[1]));
        w > 0.0 && h > 0.0 && w * h > 0.15 * size(m).min(size(found))
    })
}

/// The surest of each kind, the surest first.
fn best(found: impl IntoIterator<Item = Sighting>) -> Vec<Sighting> {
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

/// What moved in `picture`, at `boxes` (fractions of it).
pub fn look(model: &model::Model, picture: &Picture, boxes: &[Area]) -> Result<Vec<Sighting>, model::Error> {
    let (w, h) = (picture.width as f32, picture.height as f32);
    let mut found = vec![];
    for part in parts(boxes, w, h) {
        for (class, sure, b) in model.run(picture, part, SURE)? {
            let area = [b[0] / w, b[1] / h, b[2] / w, b[3] / h].map(|v| v.clamp(0.0, 1.0));
            if let Some(subject) = subject(class).filter(|_| moved(&area, boxes)) {
                found.push(Sighting { subject, sure, area });
            }
        }
    }
    Ok(best(found))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parts_hold_what_moved_with_room_around() {
        // two boxes of one cat, and a speck far away
        let boxes = [[0.40, 0.40, 0.45, 0.50], [0.46, 0.42, 0.52, 0.55], [0.90, 0.05, 0.92, 0.08]];
        let p = parts(&boxes, 1280.0, 720.0);
        assert_eq!(p.len(), 2);
        for (part, b) in [(p[0], boxes[0]), (p[0], boxes[1]), (p[1], boxes[2])] {
            assert!(part[0] <= b[0] * 1280.0 && part[1] <= b[1] * 720.0 && part[2] >= b[2] * 1280.0 && part[3] >= b[3] * 720.0, "{part:?} {b:?}");
            assert!((part[2] - part[0] - 256.0).abs() < 0.1 && (part[3] - part[1] - 256.0).abs() < 0.1, "{part:?}");
        }
        assert_eq!(parts(&[], 1280.0, 720.0), Vec::<Area>::new());
    }

    #[test]
    fn parts_stay_in_the_picture() {
        for (w, h) in [(1280.0, 720.0), (360.0, 640.0), (200.0, 100.0)] {
            for b in [[0.0, 0.0, 1.0, 1.0], [0.0, 0.0, 0.01, 0.01], [0.98, 0.97, 1.0, 1.0], [0.0, 0.4, 1.0, 0.5]] {
                let p = parts(&[b], w, h)[0];
                assert!(p[0] >= 0.0 && p[1] >= 0.0 && p[2] <= w + 0.01 && p[3] <= h + 0.01 && p[2] > p[0] && p[3] > p[1], "{p:?} of {w}x{h}");
            }
        }
    }

    #[test]
    fn only_what_moved_counts() {
        let curtain = [[0.8, 0.1, 0.9, 0.6]];
        assert!(!moved(&[0.1, 0.5, 0.5, 0.9], &curtain), "someone on the sofa");
        assert!(moved(&[0.75, 0.0, 0.95, 0.9], &curtain));
        // only its legs moved
        assert!(moved(&[0.1, 0.1, 0.3, 0.9], &[[0.12, 0.7, 0.25, 0.9]]));
        assert!(!moved(&[0.0, 0.0, 0.801, 0.5], &curtain), "they only touch");
    }

    #[test]
    fn the_surest_of_each_kind() {
        let s = |subject, sure| Sighting { subject, sure, area: [0.0; 4] };
        assert_eq!(best([s(Subject::Pet, 0.3), s(Subject::Person, 0.5), s(Subject::Pet, 0.8)]), [s(Subject::Pet, 0.8), s(Subject::Person, 0.5)]);
        assert_eq!([0, 2, 14, 15, 16, 21, 56].map(subject), [Some(Subject::Person), Some(Subject::Vehicle), Some(Subject::Bird), Some(Subject::Pet), Some(Subject::Pet), Some(Subject::Pet), None]);
    }
}
