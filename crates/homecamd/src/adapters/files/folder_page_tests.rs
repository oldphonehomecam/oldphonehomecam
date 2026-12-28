//! Folders come first, with the cameras' names.

use crate::adapters::files::folder_page::listing;

#[test]
fn a_folder_lists_folders_first_with_camera_names() {
    let dir = std::env::temp_dir().join(format!("homecam-list-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("k-1")).unwrap();
    std::fs::write(dir.join("a.txt"), "x").unwrap();
    let html = listing(&dir, &[], &[("k-1".into(), "Front <door>".into())]).unwrap();
    assert!(html.contains("Front &lt;door&gt; (k-1)"));
    assert!(html.find("k-1/").unwrap() < html.find("a.txt").unwrap());
    std::fs::remove_dir_all(dir).unwrap();
}
