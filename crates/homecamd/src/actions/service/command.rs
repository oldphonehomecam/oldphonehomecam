//! The service's command line.

use std::path::PathBuf;

use shared::command_line::die;

use crate::actions::service::keep_running::keep;
use crate::adapters::programs::folder_of_programs;
use crate::config::service::settings::folder;
use crate::config::service::usage::SERVICE_USAGE;

#[cfg(windows)]
use crate::actions::service::{set_up, windows_service};

/// Command-line entrypoint for the `service` role (`homecamd service`).
pub fn cli_main(args: &[String]) {
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        #[cfg(windows)]
        [] => windows_service::start()
            .unwrap_or_else(|e| die(&format!("not started as a service ({e})\n\n{SERVICE_USAGE}"))),
        #[cfg(windows)]
        ["set-up", store] => set_up::set_up(&PathBuf::from(store)).unwrap_or_else(|e| die(&e)),
        #[cfg(windows)]
        ["take-down"] => set_up::take_down().unwrap_or_else(|e| die(&e)),
        ["run"] | ["run", _] => {
            let dir = args.get(1).map_or_else(folder, PathBuf::from);
            let (tell, told) = std::sync::mpsc::channel();
            platform::end_with_parent(move || drop(tell));
            keep(
                &folder_of_programs(),
                &dir.join("homecam.env"),
                &dir.join("logs"),
                &told,
            )
            .unwrap_or_else(|e| die(&e));
        }
        _ => die(SERVICE_USAGE),
    }
}
