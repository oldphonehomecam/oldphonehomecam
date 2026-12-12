//! homecamd: the programs of a homecam home and its server. Each role is its own program
//! (`src/bin/`), built from this crate's folders; a role only uses its own folder and the
//! shared code. See docs/ARCHITECTURE.md, Boundaries.

pub mod camera;
pub mod image;
pub mod mjpeg;
