//! An encoder is used only when it gives everything.

use crate::adapters::ffmpeg::encoder::whole;

/// `frames` access units, the ones in `keys` with a keyframe, the first with the headers.
pub(crate) fn stream(frames: usize, keys: &[usize], headers: bool) -> Vec<u8> {
    let mut out = vec![];
    for n in 0..=frames {
        out.extend([0, 0, 0, 1, 9, 0xf0]);
        if n == 0 && headers {
            out.extend([0, 0, 1, 0x67, 1]);
        }
        out.extend([0, 0, 1, if keys.contains(&n) { 0x65 } else { 0x41 }, 1]);
    }
    out
}

#[test]
fn an_encoder_that_loses_something_is_not_used() {
    assert!(whole(&stream(59, &[0, 30], true)));
    assert!(!whole(&stream(59, &[0], true)), "one keyframe only");
    assert!(!whole(&stream(59, &[0, 30], false)), "no headers");
    assert!(!whole(&stream(40, &[0, 30], true)), "frames missing");
    assert!(!whole(&[]));
}
