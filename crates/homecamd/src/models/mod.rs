//! What the home's programs work with, and its rules: no files, network or clock here.

pub mod computers;
pub mod escaping;
pub mod gray_picture;
#[cfg(test)]
mod gray_picture_tests;
pub mod h264;
#[cfg(test)]
mod h264_tests;
pub mod home_name;
pub mod mjpeg;
#[cfg(test)]
mod mjpeg_tests;
pub mod mpeg_ts;
pub mod owner_login;
pub mod picture_size;
#[cfg(test)]
mod picture_size_tests;
pub mod recaps;
pub mod rtsp;
#[cfg(target_os = "linux")]
pub mod sign;
#[cfg(all(test, target_os = "linux"))]
mod sign_tests;
