//! The part of a recording's picture that shows: around what moved.

use domain::Recording;

/// The part of a recording's picture that shows in a 16:10 frame, around what moved: x, y, width and
/// height, as fractions of the picture.
pub(crate) fn crop(p: &Recording) -> [f64; 4] {
    const FRAME: f64 = 1.6;
    let a = if p.width > 0 && p.height > 0 {
        f64::from(p.width) / f64::from(p.height)
    } else {
        16.0 / 9.0
    };
    let widest = (FRAME / a).min(1.0);
    let edge = |i: usize, f: fn(f64, f64) -> f64, from: f64| p.boxes.iter().map(|b| f64::from(b[i])).fold(from, f);
    let (x0, y0, x1, y1) = if p.boxes.is_empty() {
        (0.0, 0.0, 1.0, 1.0)
    } else {
        (
            edge(0, f64::min, 1.0),
            edge(1, f64::min, 1.0),
            edge(2, f64::max, 0.0),
            edge(3, f64::max, 0.0),
        )
    };
    // half as much again as what moved, and never a small detail
    let w = ((x1 - x0) * 1.5)
        .max((y1 - y0) * 1.5 * FRAME / a)
        .clamp(widest * 0.6, widest);
    let h = (w * a / FRAME).min(1.0);
    [
        (f64::midpoint(x0, x1) - w / 2.0).clamp(0.0, 1.0 - w),
        (f64::midpoint(y0, y1) - h / 2.0).clamp(0.0, 1.0 - h),
        w,
        h,
    ]
}

/// The style of a picture of which `[x, y, w, h]` fills its frame.
pub(crate) fn crop_style([x, y, w, h]: [f64; 4]) -> String {
    let (w, h) = (w.max(0.01), h.max(0.01));
    format!(
        "width:{:.3}%;height:{:.3}%;left:{:.3}%;top:{:.3}%",
        100.0 / w,
        100.0 / h,
        -100.0 * x / w,
        -100.0 * y / h
    )
}
