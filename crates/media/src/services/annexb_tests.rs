//! Start codes become lengths.

use crate::*;

#[test]
fn annexb_becomes_length_prefixed() {
    let b = [0, 0, 0, 1, 0x67, 1, 2, 0, 0, 1, 0x68, 3, 0, 0, 0, 1, 0x65, 9, 9];
    assert_eq!(
        annexb_to_avc(&b),
        vec![0, 0, 0, 3, 0x67, 1, 2, 0, 0, 0, 2, 0x68, 3, 0, 0, 0, 3, 0x65, 9, 9]
    );
}
