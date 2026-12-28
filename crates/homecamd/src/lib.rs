//! homecamd: the programs of a home: the home computer (`home`), a camera on a Linux computer (`camera`), the
//! day recaps (`recaps`), the sign on the home computer's bar (`tray`), and the service that keeps them
//! running on Windows (`service`). Each has its folder in the layers it needs; what they start with is
//! their `command` in `actions`. See docs/ARCHITECTURE.md, The parts.

pub mod actions;
pub mod adapters;
pub mod config;
pub mod models;
pub mod services;
