//! Only new footage counts.

use crate::models::recaps::basis::Basis;

#[test]
fn only_new_footage_rebuilds() {
    let b = |p: &[&str], stills: usize| Basis {
        recordings: p.iter().map(ToString::to_string).collect(),
        stills,
    };
    let built = b(&["a:1", "b:1"], 100);
    assert!(!built.grew(&b(&["a:1", "b:1"], 100)), "nothing changed");
    assert!(
        !built.grew(&b(&["a:1"], 20)),
        "the disk floor took a recording and stills"
    );
    assert!(!built.grew(&b(&[], 0)), "all footage gone: the recap stays");
    assert!(built.grew(&b(&["a:1", "b:1", "c:1"], 100)), "a late recording");
    assert!(built.grew(&b(&["a:1", "b:2"], 100)), "a recording closed later");
    assert!(built.grew(&b(&["a:1", "b:1"], 110)), "late stills");
}
