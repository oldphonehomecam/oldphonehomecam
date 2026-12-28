//! Fragmented MP4 (CMAF-style), one video track.
//!
//! - [`init_segment`] + [`fragment`] write what a browser camera's `WebCodecs` encoder produces,
//!   one fragment per group of pictures (a keyframe every 2 s), so each fragment is a piece.
//! - [`split`] cuts an existing fragmented MP4 (e.g. an ffmpeg video of the kitchen recording)
//!   into its init segment and fragments, with their times.
//!
//! An init segment followed by any run of its fragments, in order, is a playable file and can be
//! fed to Media Source Extensions as is. Times use a 1 µs timescale, like `WebCodecs`.
//!
//! [`describe`] writes when and where a video was filmed into a file someone saves.

pub mod models;
pub mod services;

pub use models::{about::*, fragment::*, track::*};
pub use services::{annexb::*, describe::*, init_segment::*, rebase::*, split::*, write_fragment::*};
