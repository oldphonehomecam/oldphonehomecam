//! The sign's command line.

use crate::actions::tray::show::run;
use crate::config::tray::{camera_name, home_port, TRAY_USAGE};

/// Command-line entrypoint for the `tray` role (`homecamd tray`).
pub fn cli_main(args: &[String]) {
    use shared::command_line::die;
    if !args.is_empty() {
        die(TRAY_USAGE);
    }
    let port = home_port();
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("tokio runtime");
    if let Err(e) = rt.block_on(run(camera_name(), port)) {
        die(&format!("no tray on this desktop: {e}"));
    }
}
