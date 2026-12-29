//! The home computer's link to the server: it connects out, offers every piece the server lacks (have,
//! want, ack), reports health, relays live video and pulled videos for outside viewers, and applies
//! the owner's actions and deletes that come from outside, and asks the server what only it has
//! (a day recap). It reconnects with a backoff.

pub mod hear;
pub mod keep_linked;
pub mod link;
pub mod offer_pieces;
pub mod report_health;
pub mod socket;
