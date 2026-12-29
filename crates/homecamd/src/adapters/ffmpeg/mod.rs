//! ffmpeg: reading cameras, and encoding.

pub mod encoder;
#[cfg(test)]
mod encoder_tests;
pub mod intel_encoder;
pub mod last_picture;
pub mod pi_camera;
pub mod pipe;
#[cfg(test)]
mod pipe_tests;
pub mod recaps;
