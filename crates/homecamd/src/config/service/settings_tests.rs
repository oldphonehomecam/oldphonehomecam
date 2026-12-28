//! Settings read back as they were written.

use std::path::Path;

use crate::config::service::settings::{new_settings, settings};

#[test]
fn reads_settings_as_the_installers_write_them() {
    let s = settings(
        "# a comment\nHOME_ID=home-1\r\nSTORE_DIR=\"D:\\My videos\\Old Phone Home Cam\"\n\nNAMES_SERVER=\nX=a=b\n",
    );
    let get = |k: &str| s.get(k).map(String::as_str);
    assert_eq!(
        (get("HOME_ID"), get("STORE_DIR")),
        (Some("home-1"), Some(r"D:\My videos\Old Phone Home Cam"))
    );
    assert_eq!((get("NAMES_SERVER"), get("X"), s.len()), (Some(""), Some("a=b"), 4));
}

#[test]
fn a_new_home_has_its_own_id_and_reads_back() {
    let s = settings(&new_settings(Path::new(r"D:\Old Phone Home Cam")));
    assert_eq!(s["STORE_DIR"], r"D:\Old Phone Home Cam");
    assert!(storage::safe_id(&s["HOME_ID"]) && s["HOME_ID"].len() == 13);
    assert_ne!(s["HOME_ID"], settings(&new_settings(Path::new("x")))["HOME_ID"]);
}
