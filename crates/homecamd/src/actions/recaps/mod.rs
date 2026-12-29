//! Day recaps: for each camera and day (in the home's timezone), a picture of up to 9 moments
//! cropped to what moved, with an hourly activity strip, and a 10 s video of the best 5 moments,
//! whole room, sped up to 3x. A quiet day gets a time-lapse of its stills instead.
//!
//! The home computer builds them after midnight, for every finished day with footage and no recap (so
//! days missed while it was off get theirs too). A day is built again only when footage it lacks
//! arrives (late, from a camera's outbox) or the owner deletes something from it; footage the
//! disk floor removes never changes a recap. They are pieces like any other, so they reach the
//! server; a rebuild has a higher `seq` and replaces the older one in every store. Pictures are
//! kept, videos 90 days.

pub mod build_day;
pub mod build_missing;
pub mod by_hand;
pub mod command;
pub mod footage;
pub mod gather;
pub mod moments;
pub mod quiet_day;
pub mod store_recap;
