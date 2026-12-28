//! The Android app's calls (Kotlin class `app.homecam.Native`). A running camera is a handle
//! (a pointer as a `long`); errors are thrown as `IllegalStateException`.

pub mod camera;
pub mod frames;
pub mod home;
pub mod voice;
