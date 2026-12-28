//! A picture as the model wants it.

/// x0, y0, x1, y1
pub type Area = [f32; 4];

/// RGB, a byte each, row by row.
pub struct Picture {
    pub width: usize,
    pub height: usize,
    pub rgb: Vec<u8>,
}

impl Picture {
    pub fn jpeg(bytes: &[u8]) -> Result<Self, String> {
        let mut d = jpeg_decoder::Decoder::new(bytes);
        let px = d.decode().map_err(|e| e.to_string())?;
        let info = d.info().ok_or("a JPEG without a size")?;
        let rgb = match info.pixel_format {
            jpeg_decoder::PixelFormat::RGB24 => px,
            jpeg_decoder::PixelFormat::L8 => px.iter().flat_map(|&v| [v, v, v]).collect(),
            f => return Err(format!("a JPEG of {f:?}")),
        };
        Ok(Self {
            width: info.width.into(),
            height: info.height.into(),
            rgb,
        })
    }

    /// `part` of it fitted into a `side`×`side` square, grey around, as planes of 0 to 1; and
    /// where it went: how much larger it is, and its left and top edges.
    pub fn square(&self, part: Area, side: usize) -> (Vec<f32>, f32, [f32; 2]) {
        let (pw, ph) = (part[2] - part[0], part[3] - part[1]);
        let scale = side as f32 / pw.max(ph);
        let (w, h) = (
            ((pw * scale).round() as usize).clamp(1, side),
            ((ph * scale).round() as usize).clamp(1, side),
        );
        let (left, top) = ((side - w) / 2, (side - h) / 2);
        let across = weights(part[0], pw, w, self.width);
        let down = weights(part[1], ph, h, self.height);
        let mut out = vec![114.0 / 255.0; 3 * side * side];
        // across first, only the rows that are needed
        let (y0, y1) = (down[0].0, down[h - 1].0 + down[h - 1].1.len());
        let mut rows = vec![0.0_f32; (y1 - y0) * w * 3];
        for (row, y) in rows.chunks_exact_mut(w * 3).zip(y0..y1) {
            let line = &self.rgb[y * self.width * 3..][..self.width * 3];
            for (px, (from, ws)) in row.as_chunks_mut::<3>().0.iter_mut().zip(&across) {
                for (s, k) in line[from * 3..].as_chunks::<3>().0.iter().zip(ws) {
                    for (v, c) in px.iter_mut().zip(s) {
                        *v += k * f32::from(*c);
                    }
                }
            }
        }
        for (y, (from, ws)) in down.iter().enumerate() {
            for x in 0..w {
                for c in 0..3 {
                    let v: f32 = ws
                        .iter()
                        .enumerate()
                        .map(|(i, k)| k * rows[((from - y0 + i) * w + x) * 3 + c])
                        .sum();
                    out[(c * side + top + y) * side + left + x] = v / 255.0;
                }
            }
        }
        (out, scale, [left as f32, top as f32])
    }
}

/// For each of `n` pixels made from `len` ones starting at `start`: the first it takes from (of
/// `max`), and how much of each. Smooth both ways: a larger picture and a smaller one.
fn weights(start: f32, len: f32, n: usize, max: usize) -> Vec<(usize, Vec<f32>)> {
    let step = len / n as f32;
    let reach = step.max(1.0);
    (0..n)
        .map(|i| {
            let mid = start + (i as f32 + 0.5) * step;
            let from = ((mid - reach).floor().max(0.0) as usize).min(max - 1);
            let to = ((mid + reach).ceil() as usize).clamp(from + 1, max);
            let mut w: Vec<f32> = (from..to)
                .map(|p| (1.0 - (p as f32 + 0.5 - mid).abs() / reach).max(0.0))
                .collect();
            let sum: f32 = w.iter().sum();
            if sum > 0.0 {
                for v in &mut w {
                    *v /= sum;
                }
            } else {
                w[0] = 1.0;
            }
            (from, w)
        })
        .collect()
}
