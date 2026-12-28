//! A smaller frame looks the same.

use crate::services::shrink::shrink;

#[test]
fn shrink_averages_blocks() {
    let (w, h, stride) = (640, 368, 700);
    let y = vec![100u8; stride * h];
    let s = shrink(&y, w, h, stride);
    assert_eq!(s.len(), detect::W * detect::H);
    assert!(s.iter().all(|&v| v == 100));
}
