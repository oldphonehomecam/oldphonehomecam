//! The part of a picture a tile shows.

/// The part of a picture showing what moved, at 16:9, as fractions of its width and height:
/// (w, h, x, y). Room around the movement, and at least 45% of the width.
pub(crate) fn crop(boxes: &[[f32; 4]], aspect: f64) -> (f64, f64, f64, f64) {
    // in units of the picture's height: it is `aspect` wide and 1 high
    let (w_full, ratio) = (aspect, 16.0 / 9.0);
    let (cx, cy, mut cw) = if boxes.is_empty() {
        (w_full / 2.0, 0.5, w_full)
    } else {
        let x0 = f64::from(boxes.iter().map(|b| b[0]).fold(1.0, f32::min));
        let y0 = f64::from(boxes.iter().map(|b| b[1]).fold(1.0, f32::min));
        let x1 = f64::from(boxes.iter().map(|b| b[2]).fold(0.0, f32::max));
        let y1 = f64::from(boxes.iter().map(|b| b[3]).fold(0.0, f32::max));
        (
            f64::midpoint(x0, x1) * w_full,
            f64::midpoint(y0, y1),
            ((x1 - x0) * w_full * 1.6)
                .max((y1 - y0) * 1.6 * ratio)
                .max(w_full * 0.45),
        )
    };
    cw = cw.min(w_full);
    let mut ch = cw / ratio;
    if ch > 1.0 {
        ch = 1.0;
        cw = ratio;
    }
    let left = (cx - cw / 2.0).clamp(0.0, w_full - cw);
    let top = (cy - ch / 2.0).clamp(0.0, 1.0 - ch);
    (cw / w_full, ch, left / w_full, top)
}
