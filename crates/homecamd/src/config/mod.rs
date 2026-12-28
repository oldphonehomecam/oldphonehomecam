//! What a home's programs are told when they start: settings from the environment, and how to use them.

pub mod camera;
pub mod computer;
pub mod ffmpeg;
pub mod recaps;
pub mod service;
pub mod store;
pub mod time_zone;
#[cfg(target_os = "linux")]
pub mod tray;
