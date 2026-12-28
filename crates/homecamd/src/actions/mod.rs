//! What the home's programs do, step by step.

pub mod camera;
pub mod cloud;
pub mod computers;
pub mod home;
pub mod page;
pub mod recaps;
pub mod service;
pub mod state;
#[cfg(target_os = "linux")]
pub mod tray;
pub mod wifi;
