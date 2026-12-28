//! Reading MPEG-TS, which ffmpeg gives us a camera's own video in: each frame as the camera made it,
//! with the camera's time. Only what ffmpeg's muxer writes: one program with one video stream.

pub mod headers;
pub mod reader;
#[cfg(test)]
mod reader_tests;
#[cfg(test)]
mod written;
