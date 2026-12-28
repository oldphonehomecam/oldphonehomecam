//! Light-invariant change detection for fixed cameras, and grouping into recordings.
//!
//! Input: gray frames of [`W`] x [`H`] pixels at a steady rate (2 fps by default). No I/O here.
//!
//! The frame is cut into 8x8 blocks. Each block is compared with a background model by
//! *structure* rather than brightness:
//!   - textured blocks: zero-mean normalized correlation, which ignores gain and offset, so
//!     lamps, sun, clouds and auto-exposure do not count as change;
//!   - flat blocks: mean difference after a *local* gain (median brightness ratio of the
//!     5x5 neighbourhood), so uneven light (a lamp in one corner) does not count either.
//!
//! A block "changed" differs from the background; it "moves" if it also differs from the
//! previous frame. A recording needs some frames with movement, so a light switching on (one
//! frame of movement, then a static difference) is reported as [`Closed::Light`], not as
//! motion. Static differences are absorbed into the background after `absorb_secs`. Blocks
//! that flicker on their own (clocks burned into the picture, LEDs) or stay busy for hours
//! (screens, trees) are muted.

pub mod models;
pub mod services;

pub use models::{frame::*, params::*, recording::*};
pub use services::{detector::Detector, grouper::Grouper};
