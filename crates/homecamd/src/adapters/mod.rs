//! What the home's programs reach outside themselves: the network, files, ffmpeg, the desktop.

pub mod cloud;
pub mod computers;
pub mod ffmpeg;
pub mod files;
pub mod http;
pub mod mdns;
pub mod names;
pub mod network;
#[cfg(test)]
mod network_tests;
pub mod onvif;
pub mod open_store;
pub mod programs;
pub mod speaker;
pub mod terminal;
#[cfg(target_os = "linux")]
pub mod tray;
pub mod wifi;
#[cfg(windows)]
pub mod windows;
