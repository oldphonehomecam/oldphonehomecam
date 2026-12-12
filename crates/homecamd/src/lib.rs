//! homecamd: the programs of a homecam home and its server, one per role (`src/bin/`):
//! `homecamd-camera` (capture), `homecamd-agent` (home), `homecamd-recaps` (recaps) and
//! `homecamd-server` (cloud). Each role's code is its folder; a role uses only its own folder
//! and `common`. See docs/ARCHITECTURE.md, Boundaries.

pub mod camera;
pub mod cloud;
pub mod common;
pub mod home;
pub mod recaps;
