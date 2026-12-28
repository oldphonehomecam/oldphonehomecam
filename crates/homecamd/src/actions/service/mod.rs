//! Keeping the home's programs running where there's no systemd (`homecamd service`, on Windows): it
//! reads the home's settings, starts the home computer and the recaps next to it, starts again one that ended,
//! and writes what they say to files.

pub mod command;
pub mod keep_running;
#[cfg(test)]
mod keep_running_tests;
#[cfg(windows)]
pub mod set_up;
#[cfg(windows)]
pub mod windows_service;
