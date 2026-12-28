//! What every system is to answer.

use crate::*;

#[test]
fn this_computer_answers() {
    let dir = std::env::temp_dir();
    let (free, total) = disk_space(&dir).unwrap();
    assert!(free > 0 && total >= free);
    assert!(host_name().is_some_and(|n| !n.is_empty() && n == n.trim()));
    assert!(local_offset(0).abs() <= 14 * 3600);
    assert_eq!(
        netmask([203, 0, 113, 7].into()),
        None,
        "not an address of this computer"
    );
    assert!(netmask([127, 0, 0, 1].into()).is_some());
}
