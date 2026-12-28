//! Sizes keep their shape.

use crate::models::picture_size::out_size;

#[test]
fn sizes_keep_the_shape() {
    assert_eq!(out_size((1920, 1080), 720), (1280, 720));
    assert_eq!(out_size((1920, 1080), 1080), (1920, 1080));
    assert_eq!(out_size((1280, 720), 1080), (1280, 720));
    assert_eq!(out_size((640, 480), 360), (480, 360));
}
