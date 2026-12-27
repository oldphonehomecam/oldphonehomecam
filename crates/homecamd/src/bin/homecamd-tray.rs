//! homecamd-tray: the sign on the home computer's bar (tray): red while this computer's webcam
//! records, with "Stop camera" one click away; the home's state and page.

use homecamd::common::cli::die;
#[cfg(target_os = "linux")]
use homecamd::common::cli::opt_env;

const USAGE: &str = "usage:
  homecamd-tray
      the tray icon of this computer's homecam. Environment: AGENT_HTTP (the agent's port on
      this computer, e.g. 0.0.0.0:8766) and CAM_NAME (this computer's webcam, if it has one)";

#[cfg(not(target_os = "linux"))]
fn main() {
    die(&format!("only on a Linux desktop\n\n{USAGE}"));
}

#[cfg(target_os = "linux")]
fn main() {
    if std::env::args().nth(1).is_some() {
        die(USAGE);
    }
    let port = opt_env("AGENT_HTTP").and_then(|a| a.rsplit(':').next().and_then(|p| p.parse().ok())).unwrap_or(8766);
    let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().expect("tokio runtime");
    if let Err(e) = rt.block_on(homecamd::tray::run(opt_env("CAM_NAME").unwrap_or_default(), port)) {
        die(&format!("no tray on this desktop: {e}"));
    }
}
