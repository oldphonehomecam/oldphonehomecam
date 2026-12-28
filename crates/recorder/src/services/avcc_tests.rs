//! An encoder's setup, read.

use crate::services::avcc::avcc;

#[test]
fn avcc_from_sps_and_pps() {
    let cfg = [
        0, 0, 0, 1, 0x67, 0x64, 0x00, 0x1f, 0xac, 0, 0, 0, 1, 0x68, 0xee, 0x3c, 0x80,
    ];
    let a = avcc(&cfg).unwrap();
    assert_eq!(&a[..6], &[1, 0x64, 0x00, 0x1f, 0xff, 0xe1]);
    assert_eq!(&a[6..8], &[0, 5]);
    assert_eq!(a[13], 1);
    assert_eq!(&a[14..16], &[0, 4]);
}
