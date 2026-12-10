//! JPEG in, analysis frame or period picture out.

use std::path::Path;

use detect::{box_fraction, H, W};
use jpeg_decoder::Decoder;

pub type Error = Box<dyn std::error::Error + Send + Sync>;

/// The analysis frame (`W` x `H` gray) of a JPEG. The decoder scales by 1/2, 1/4 or 1/8 while
/// decoding, so most of the IDCT work is skipped; then RGB is turned into luma (BT.601).
pub fn gray(jpeg: &[u8]) -> Result<Vec<u8>, Error> {
    let mut d = Decoder::new(jpeg);
    let (w, h) = d.scale(W as u16, H as u16)?;
    let px = d.decode()?;
    let (w, h) = (w as usize, h as usize);
    let y: Vec<u8> = match px.len() / (w * h).max(1) {
        1 => px,
        3 => px.as_chunks::<3>().0.iter().map(|&[r, g, b]| ((77 * r as u32 + 150 * g as u32 + 29 * b as u32 + 128) >> 8) as u8).collect(),
        n => return Err(format!("unexpected {n} bytes per pixel").into()),
    };
    Ok(resize(&y, w, h, W, H))
}

/// Bilinear resize of a gray image.
fn resize(src: &[u8], sw: usize, sh: usize, dw: usize, dh: usize) -> Vec<u8> {
    if (sw, sh) == (dw, dh) {
        return src.to_vec();
    }
    let mut out = vec![0u8; dw * dh];
    let (fx, fy) = (sw as f32 / dw as f32, sh as f32 / dh as f32);
    for y in 0..dh {
        let sy = ((y as f32 + 0.5) * fy - 0.5).clamp(0.0, (sh - 1) as f32);
        let (y0, ty) = (sy as usize, sy.fract());
        let y1 = (y0 + 1).min(sh - 1);
        for x in 0..dw {
            let sx = ((x as f32 + 0.5) * fx - 0.5).clamp(0.0, (sw - 1) as f32);
            let (x0, tx) = (sx as usize, sx.fract());
            let x1 = (x0 + 1).min(sw - 1);
            let p = |xx: usize, yy: usize| src[yy * sw + xx] as f32;
            let top = p(x0, y0) * (1.0 - tx) + p(x1, y0) * tx;
            let bot = p(x0, y1) * (1.0 - tx) + p(x1, y1) * tx;
            out[y * dw + x] = (top * (1.0 - ty) + bot * ty).round() as u8;
        }
    }
    out
}

/// Decode the full-resolution JPEG, draw a red box around each changed area, save it as `dst`.
pub fn picture(jpeg: &[u8], boxes: &[[usize; 4]], dst: &Path) -> Result<(), Error> {
    let (mut rgb, w, h) = rgb(jpeg)?;
    let t = (w / 320).max(2); // line thickness
    for b in boxes.iter().take(12) {
        let [fx, fy, fw, fh] = box_fraction(b);
        let (x0, y0) = ((fx * w as f64) as usize, (fy * h as f64) as usize);
        let (x1, y1) = ((((fx + fw) * w as f64) as usize).min(w - 1), (((fy + fh) * h as f64) as usize).min(h - 1));
        for y in y0..=y1 {
            for x in x0..=x1 {
                let edge = x < x0 + t || x + t > x1 || y < y0 + t || y + t > y1;
                if edge {
                    rgb[(y * w + x) * 3..(y * w + x) * 3 + 3].copy_from_slice(&[255, 0, 0]);
                }
            }
        }
    }
    let tmp = dst.with_extension("jpg.tmp");
    jpeg_encoder::Encoder::new_file(&tmp, 85)?.encode(&rgb, w as u16, h as u16, jpeg_encoder::ColorType::Rgb)?;
    std::fs::rename(&tmp, dst)?;
    Ok(())
}

/// Full-size RGB of a JPEG (a gray camera's is expanded to RGB).
fn rgb(jpeg: &[u8]) -> Result<(Vec<u8>, usize, usize), Error> {
    let mut d = Decoder::new(jpeg);
    let mut px = d.decode()?;
    let info = d.info().ok_or("no image info")?;
    let (w, h) = (info.width as usize, info.height as usize);
    if px.len() != w * h * 3 {
        px = px.iter().flat_map(|&v| [v, v, v]).collect();
    }
    Ok((px, w, h))
}

/// The same picture at another JPEG quality (stills between periods are kept smaller).
pub fn recompress(jpeg: &[u8], quality: u8) -> Result<Vec<u8>, Error> {
    let (px, w, h) = rgb(jpeg)?;
    let mut out = Vec::with_capacity(jpeg.len() / 2);
    jpeg_encoder::Encoder::new(&mut out, quality).encode(&px, w as u16, h as u16, jpeg_encoder::ColorType::Rgb)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gray_of_a_720p_jpeg_is_analysis_sized_and_keeps_brightness() {
        let (w, h) = (1280u16, 720u16);
        // left half dark, right half bright
        let px: Vec<u8> = (0..w as usize * h as usize).flat_map(|i| if i % w as usize >= 640 { [200u8; 3] } else { [40u8; 3] }).collect();
        let mut jpg = Vec::new();
        jpeg_encoder::Encoder::new(&mut jpg, 90).encode(&px, w, h, jpeg_encoder::ColorType::Rgb).unwrap();
        let g = gray(&jpg).unwrap();
        assert_eq!(g.len(), W * H);
        let (l, r) = (g[H / 2 * W + 40] as i32, g[H / 2 * W + W - 40] as i32);
        assert!((l - 40).abs() <= 3 && (r - 200).abs() <= 3, "left {l} right {r}");
    }
}
