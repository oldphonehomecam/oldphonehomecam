//! Ready-made cameras on the home's network (Wi-Fi cameras, recorders): the owner adds one at home,
//! with its login, and this computer records it from then on. Each has its own recorder, the same
//! program as for a webcam (`homecamd camera`), so that one that fails takes nothing with it; to the
//! home it's a camera like the others.
//!
//! Their logins stay on this computer: `<store>/wifi-cameras/<camera>/`, readable by its user only.
//! They never go to the server, nor to the home's other computers.

pub mod act;
pub mod look;
#[cfg(test)]
mod look_tests;
pub mod record;
pub mod start;
pub mod usual_places;
