//! A camera's frame, as small as the detector wants it.

/// Average `y` (a `w`×`h` plane, rows `stride` apart) down to the detector's size.
pub fn shrink(y: &[u8], w: usize, h: usize, stride: usize) -> Vec<u8> {
    let (tw, th) = (detect::W, detect::H);
    let mut out = vec![0u8; tw * th];
    if w == 0 || h == 0 || y.len() < (h - 1) * stride + w {
        return out;
    }
    for ty in 0..th {
        let (y0, y1) = (ty * h / th, ((ty + 1) * h / th).max(ty * h / th + 1));
        for tx in 0..tw {
            let (x0, x1) = (tx * w / tw, ((tx + 1) * w / tw).max(tx * w / tw + 1));
            let mut sum = 0u32;
            for row in y0..y1 {
                sum += y[row * stride + x0..row * stride + x1]
                    .iter()
                    .map(|&v| u32::from(v))
                    .sum::<u32>();
            }
            out[ty * tw + tx] = (sum / ((y1 - y0) * (x1 - x0)) as u32) as u8;
        }
    }
    out
}
