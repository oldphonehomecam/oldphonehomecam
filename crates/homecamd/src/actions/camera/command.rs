//! The camera's command line.

use std::sync::atomic::{AtomicBool, Ordering};

use crate::actions::camera::record::run;
use crate::adapters::programs::end_with_parent;
use crate::config::camera::from_env::camera_dir;
use crate::config::camera::settings::Config;
use crate::config::camera::usage::CAMERA_USAGE;

pub(crate) static STOPPING: AtomicBool = AtomicBool::new(false);

#[cfg(unix)]
pub(crate) extern "C" fn on_term(_: i32) {
    STOPPING.store(true, Ordering::SeqCst);
}

/// Command-line entrypoint for the `camera` role (`homecamd camera`).
pub fn cli_main(args: &[String]) {
    use shared::command_line::die;
    let dir = camera_dir();
    match args.first().map(String::as_str) {
        Some("id") => match recorder::camera_id(&dir) {
            Ok(id) => println!("{id}"),
            Err(e) => die(&e),
        },
        None => {
            let c = Config::from_env(dir);
            end_with_parent(|| STOPPING.store(true, Ordering::SeqCst));
            // SAFETY: the handler only stores to an atomic, which is signal-safe
            #[cfg(unix)]
            unsafe {
                libc::signal(libc::SIGTERM, on_term as *const () as libc::sighandler_t);
                libc::signal(libc::SIGINT, on_term as *const () as libc::sighandler_t);
            }
            if let Err(e) = run(&c, &STOPPING) {
                die(&e);
            }
        }
        _ => die(CAMERA_USAGE),
    }
}
