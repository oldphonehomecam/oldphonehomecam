//! homecamd: the programs of a homecam home and its server, one per role (`src/bin/`):
//! `homecamd-camera` (capture), `homecamd-computer` (home), `homecamd-recaps` (recaps) and
//! `homecamd-server` (cloud), and `homecamd-tray` (tray: the sign on the home computer's bar). Each role's code is its folder; a role uses only its own folder
//! and `common`. See docs/ARCHITECTURE.md, The parts.

pub mod camera;
pub mod common;
pub mod home;
pub mod recaps;
pub mod service;
#[cfg(target_os = "linux")]
pub mod tray;
