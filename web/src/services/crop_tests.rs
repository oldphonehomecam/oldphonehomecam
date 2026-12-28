//! The part of a picture that shows.

use crate::services::crop::crop;
use crate::services::day_groups_tests::vid;

#[test]
fn the_picture_shows_what_moved() {
    let mut p = vid("a", 0, 0, 1.0).p;
    p.boxes = vec![[0.8, 0.8, 0.9, 0.95]];
    let [x, y, w, h] = crop(&p);
    assert!(x <= 0.8 && x + w >= 0.9 && y <= 0.8 && y + h >= 0.95 && x + w <= 1.0 + 1e-9 && y + h <= 1.0 + 1e-9);
    // a tall picture in a wide frame, its whole width
    (p.width, p.height, p.boxes) = (720, 1280, vec![[0.1, 0.4, 0.9, 0.5]]);
    let [_, y, w, h] = crop(&p);
    assert!(w > 0.99 && h < 0.4 && y <= 0.45 && y + h >= 0.45);
}
