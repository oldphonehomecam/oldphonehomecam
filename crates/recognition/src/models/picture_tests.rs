//! Parts of a picture, and JPEGs.

use crate::models::picture::Picture;

/// Red on the left half, blue on the right.
fn halves(width: usize, height: usize) -> Picture {
    Picture {
        width,
        height,
        rgb: (0..width * height)
            .flat_map(|i| {
                if i % width < width / 2 {
                    [255, 0, 0]
                } else {
                    [0, 0, 255]
                }
            })
            .collect(),
    }
}

#[test]
fn a_part_fills_the_square_and_keeps_its_shape() {
    let p = halves(200, 100);
    let at = |v: &[f32], c: usize, x: usize, y: usize| v[(c * 64 + y) * 64 + x];
    // all of it: twice as wide as high, grey above and below
    let (v, scale, edge) = p.square([0.0, 0.0, 200.0, 100.0], 64);
    assert_eq!((scale, edge), (0.32, [0.0, 16.0]));
    assert!(
        (at(&v, 0, 5, 5) - 114.0 / 255.0).abs() < 1e-3
            && (at(&v, 0, 5, 32) - 1.0).abs() < 1e-3
            && at(&v, 0, 60, 32) < 1e-3
            && (at(&v, 2, 60, 32) - 1.0).abs() < 1e-3
    );
    // a small part of the right half, made larger
    let (v, scale, edge) = p.square([150.0, 20.0, 182.0, 52.0], 64);
    assert_eq!((scale, edge), (2.0, [0.0, 0.0]));
    assert!(v[..64 * 64].iter().all(|r| *r < 1e-3) && v[2 * 64 * 64..].iter().all(|b| (b - 1.0).abs() < 1e-3));
    // up to its very edge
    p.square([168.0, 68.0, 200.0, 100.0], 640);
}

#[test]
fn reads_jpegs() {
    let p = halves(64, 32);
    let mut jpg = vec![];
    jpeg_encoder::Encoder::new(&mut jpg, 95)
        .encode(&p.rgb, 64, 32, jpeg_encoder::ColorType::Rgb)
        .unwrap();
    let q = Picture::jpeg(&jpg).unwrap();
    assert_eq!((q.width, q.height, q.rgb.len()), (64, 32, 64 * 32 * 3));
    assert!(q.rgb[0] > 200 && q.rgb[2] < 60);
    assert!(Picture::jpeg(b"not a picture").is_err());
}
