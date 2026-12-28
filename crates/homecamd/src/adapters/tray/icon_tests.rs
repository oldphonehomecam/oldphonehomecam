//! A disc and a ring.

use crate::adapters::tray::icon::icon;
use crate::models::sign::Look;

#[test]
fn icons() {
    let i = icon(Look::Recording, 32);
    assert_eq!(i.data.len(), 32 * 32 * 4);
    // the middle is solid red, the corner clear
    let px = |x: usize, y: usize| &i.data[(y * 32 + x) * 4..(y * 32 + x) * 4 + 4];
    assert_eq!(px(16, 16), [255, 0xe5, 0x48, 0x4d]);
    assert_eq!(px(0, 0)[0], 0);
    // a ring is clear in the middle
    let r = icon(Look::Running, 32);
    assert_eq!(r.data[(16 * 32 + 16) * 4], 0);
}
