//! Frames come out whole, however the bytes come in.

use crate::models::mjpeg::Splitter;

pub(crate) fn jpeg(seed: u8) -> Vec<u8> {
    let (w, h) = (64u16, 48u16);
    let px: Vec<u8> = (0..w as usize * h as usize * 3)
        .map(|i| (i as u8).wrapping_mul(seed) ^ seed)
        .collect();
    let mut out = Vec::new();
    jpeg_encoder::Encoder::new(&mut out, 80)
        .encode(&px, w, h, jpeg_encoder::ColorType::Rgb)
        .unwrap();
    out
}

#[test]
fn splits_concatenated_jpegs_in_any_chunking() {
    let frames: Vec<Vec<u8>> = (1..=5).map(jpeg).collect();
    let mut stream = b"garbage before".to_vec();
    for f in &frames {
        stream.extend_from_slice(f);
    }
    for chunk in [1, 2, 3, 7, 100, 4096, stream.len()] {
        let mut s = Splitter::new();
        let mut got = vec![];
        for c in stream.chunks(chunk) {
            s.push(c, |f| got.push(f.to_vec()));
        }
        assert_eq!(got, frames, "chunk size {chunk}");
    }
}

#[test]
fn resyncs_after_a_truncated_frame() {
    let (a, b) = (jpeg(3), jpeg(9));
    let mut stream = a[..a.len() / 2].to_vec(); // cut in the middle of the entropy data
    stream.extend_from_slice(&b);
    let mut s = Splitter::new();
    let mut got = vec![];
    s.push(&stream, |f| got.push(f.to_vec()));
    // the cut frame swallows bytes until the next real marker; the following frame must come out whole
    assert_eq!(got.last(), Some(&b));
}
