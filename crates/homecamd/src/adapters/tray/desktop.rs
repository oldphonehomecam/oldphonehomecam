//! This computer's webcam unit (systemd), and pages in the browser.

use std::process::Command;

pub(crate) const CAMERA_UNIT: &str = "homecam-camera.service";

/// The webcam's unit: None if it isn't installed here.
pub(crate) fn camera_state() -> Option<bool> {
    let out = Command::new("systemctl")
        .args([
            "--user",
            "show",
            CAMERA_UNIT,
            "-p",
            "LoadState",
            "-p",
            "ActiveState",
            "--value",
        ])
        .output()
        .ok()?;
    let out = String::from_utf8_lossy(&out.stdout);
    let mut lines = out.lines();
    let (load, active) = (lines.next()?, lines.next()?);
    (load == "loaded").then_some(matches!(active, "active" | "activating" | "reloading"))
}

pub(crate) fn systemctl(verb: &str) {
    let _ = Command::new("systemctl").args(["--user", verb, CAMERA_UNIT]).spawn();
}

pub(crate) fn open(url: &str) {
    let _ = Command::new("xdg-open").arg(url).spawn();
}
