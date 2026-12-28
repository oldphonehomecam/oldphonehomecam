//! Which parts of a picture are worth a look, and whether what was found there is what moved.

use crate::models::picture::Area;

/// at most this many parts of a picture are looked at, the largest first
const PARTS: usize = 2;

/// a part is at least this wide, pixels of the picture, with this much room around what moved
const LEAST: f32 = 256.0;

const ROOM: f32 = 1.5;

/// boxes closer than this are one part, pixels
const NEAR: f32 = 60.0;

/// The parts of a `w`×`h` picture where something moved, as squares with room around: `boxes`
/// (fractions of it) near each other together, the largest first.
pub fn parts(boxes: &[Area], w: f32, h: f32) -> Vec<Area> {
    let mut groups: Vec<Area> = boxes.iter().map(|b| [b[0] * w, b[1] * h, b[2] * w, b[3] * h]).collect();
    let near =
        |a: &Area, b: &Area| a[0] - NEAR < b[2] && b[0] - NEAR < a[2] && a[1] - NEAR < b[3] && b[1] - NEAR < a[3];
    while let Some((i, k)) = (0..groups.len())
        .flat_map(|i| (i + 1..groups.len()).map(move |k| (i, k)))
        .find(|&(i, k)| near(&groups[i], &groups[k]))
    {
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
pub(crate) fn moved(found: &Area, boxes: &[Area]) -> bool {
    let size = |b: &Area| ((b[2] - b[0]) * (b[3] - b[1])).max(1e-6);
    boxes.iter().any(|m| {
        let (w, h) = (
            found[2].min(m[2]) - found[0].max(m[0]),
            found[3].min(m[3]) - found[1].max(m[1]),
        );
        w > 0.0 && h > 0.0 && w * h > 0.15 * size(m).min(size(found))
    })
}
