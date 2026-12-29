//! Several computers in one home (docs/ARCHITECTURE.md, Several home computers): one is in charge
//! and does everything a home's only computer does; the others keep a copy of all it has and watch
//! it. When it's gone for 30 s the next one takes over, and gives it back once it has caught up.
//!
//! - who: each has a key; the owner lets a new one in, by the 4 digits both show. A record per
//!   computer (`computer:<id>`) and which one is the main (`main`) are settings all of them share.
//! - talking: the one that joined later connects to the earlier ones' `/ws/computer`, over TLS. Their
//!   certificates are self-signed, so each signs the certificate it sees with its key: one in
//!   between can't pass for either.
//! - the copy: settings with the time they changed (the newest wins), and pieces, named by their
//!   content. Both can take in recordings at the same time, cut off from each other, and end up
//!   the same: nothing needs a majority.

pub mod addresses;
pub mod answer;
pub mod ask_owner;
pub mod connect;
pub mod decide;
pub mod dial;
pub mod list;
pub mod owner_acts;
pub mod prove;
pub mod records;
pub mod secrets;
pub mod talk;
pub mod watch_over;
