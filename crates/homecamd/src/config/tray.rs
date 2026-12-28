//! The sign's settings, and how its program is used.

use shared::command_line::opt_env;

pub(crate) const TRAY_USAGE: &str = "usage:
  homecamd tray
      the tray icon of this computer's homecam. Environment: HTTP_ADDR (the home computer's port on
      this computer, e.g. 0.0.0.0:8766) and CAMERA_NAME (this computer's webcam, if it has one)";

/// The home computer's page on this computer.
pub(crate) fn home_port() -> u16 {
    opt_env("HTTP_ADDR")
        .and_then(|a| a.rsplit(':').next().and_then(|p| p.parse().ok()))
        .unwrap_or(8766)
}

/// This computer's webcam, as the home calls it.
pub(crate) fn camera_name() -> String {
    opt_env("CAMERA_NAME").unwrap_or_default()
}
