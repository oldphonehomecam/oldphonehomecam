//! No path leaves the home's folder.

use crate::adapters::files::video_folder::{inside, parts};

#[test]
fn nothing_steps_outside_the_home_folder() {
    assert_eq!(parts("/k-1/2026/12/15/").unwrap(), ["k-1", "2026", "12", "15"]);
    assert!(parts("/../index.sqlite").is_none());
    assert!(parts("/%2e%2e/name.json").is_none());
    assert!(parts("/k-1/%2F..").is_none());
    assert!(parts("/.hidden").is_none());
    let dir = std::env::temp_dir().join(format!("homecam-files-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("home/k-1")).unwrap();
    std::fs::write(dir.join("name.json"), "secret").unwrap();
    std::os::unix::fs::symlink(dir.join("name.json"), dir.join("home/k-1/link")).unwrap();
    let base = dir.join("home");
    assert!(inside(&base, &["k-1".into()]).is_some());
    assert!(
        inside(&base, &["k-1".into(), "link".into()]).is_none(),
        "a link out of the folder"
    );
    std::fs::remove_dir_all(dir).unwrap();
}
