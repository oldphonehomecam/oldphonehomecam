//! The sign on the home computer's bar (`homecamd tray`, docs/design/SYSTEM.md §18): a tray icon
//! (`StatusNotifierItem`) that is red while this computer's webcam records, neutral while only the
//! home runs here, amber when the home isn't running; its menu stops and starts the webcam in one
//! click and opens the home's page. A notification says when the webcam starts, with "Stop".
//! It reads the webcam's state from systemd (`homecam-camera.service`) and the home's from the
//! home computer's `/api/status`.

pub mod command;
pub mod show;
