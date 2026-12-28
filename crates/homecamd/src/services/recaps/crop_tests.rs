//! It stays inside the picture, at 16:9.

use crate::services::recaps::crop::crop;

#[test]
fn crops_stay_inside_and_keep_16_9() {
    for (boxes, aspect) in [
        (vec![], 16.0 / 9.0),
        (vec![[0.9, 0.8, 1.0, 1.0]], 16.0 / 9.0),
        (vec![[0.0, 0.0, 0.05, 0.05]], 4.0 / 3.0),
        (vec![[0.1, 0.1, 0.9, 0.9]], 16.0 / 9.0),
    ] {
        let (w, h, x, y) = crop(&boxes, aspect);
        assert!(
            x >= 0.0 && y >= 0.0 && x + w <= 1.0 + 1e-9 && y + h <= 1.0 + 1e-9,
            "{boxes:?}"
        );
        assert!((w * aspect / h - 16.0 / 9.0).abs() < 1e-6, "{boxes:?}");
    }
    // small movement: at least 45% of the width around it
    assert!((crop(&[[0.5, 0.5, 0.52, 0.52]], 16.0 / 9.0).0 - 0.45).abs() < 1e-9);
}
