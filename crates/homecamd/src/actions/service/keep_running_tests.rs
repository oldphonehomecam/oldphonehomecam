//! What ended starts again, and all stop when told.

use std::time::Duration;

use crate::actions::service::keep_running::keep;

/// A script stands in for the programs: one ends by itself, both end when told.
#[cfg(unix)]
#[test]
fn starts_again_what_ended_and_stops_all() {
    use std::os::unix::fs::PermissionsExt;
    let dir = std::env::temp_dir().join(format!("homecam-service-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let f = dir.join("homecamd");
    std::fs::write(&f, "#!/bin/sh\ncase $1 in\ncomputer) echo computer $HOME_ID; cat >/dev/null; echo computer done ;;\nrecaps) echo recaps; exit 3 ;;\nesac\n").unwrap();
    std::fs::set_permissions(&f, std::fs::Permissions::from_mode(0o755)).unwrap();
    std::fs::write(dir.join("env"), "HOME_ID=home-1\n").unwrap();
    let (tell, told) = std::sync::mpsc::channel();
    let d = dir.clone();
    let t = std::thread::spawn(move || keep(&d, &d.join("env"), &d.join("logs"), &told));
    std::thread::sleep(Duration::from_millis(6500));
    drop(tell);
    t.join().unwrap().unwrap();
    let said = |n: &str| std::fs::read_to_string(dir.join(format!("logs/{n}.log"))).unwrap();
    assert_eq!(said("computer"), "computer home-1\ncomputer done\n");
    assert_eq!(said("recaps"), "recaps\nrecaps\n", "started again after 5 s");
    std::fs::remove_dir_all(dir).unwrap();
}
