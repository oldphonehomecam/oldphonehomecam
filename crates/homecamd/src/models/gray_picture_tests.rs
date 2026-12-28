//! The detector's frame keeps the picture's brightness.

use detect::{H, W};

use crate::models::gray_picture::gray;

#[test]
fn gray_of_a_720p_jpeg_is_analysis_sized_and_keeps_brightness() {
    let (w, h) = (1280u16, 720u16);
    // left half dark, right half bright
    let px: Vec<u8> = (0..w as usize * h as usize)
        .flat_map(|i| if i % w as usize >= 640 { [200u8; 3] } else { [40u8; 3] })
        .collect();
    let mut jpg = Vec::new();
    jpeg_encoder::Encoder::new(&mut jpg, 90)
        .encode(&px, w, h, jpeg_encoder::ColorType::Rgb)
        .unwrap();
    let g = gray(&jpg).unwrap();
    assert_eq!(g.len(), W * H);
    let (l, r) = (i32::from(g[H / 2 * W + 40]), i32::from(g[H / 2 * W + W - 40]));
    assert!((l - 40).abs() <= 3 && (r - 200).abs() <= 3, "left {l} right {r}");
}
