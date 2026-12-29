//! What the home computer and the cloud server both do, once: certificates and pages over TLS, the
//! owner's login, taking in and sending pieces, retention and the disk floor, live video, the owner's
//! voice to a camera, and what the programs of a home note for each other in its store.
//!
//! Its modules are named by what is in them and used without their layer: `shared::password`,
//! `shared::retention`.

mod actions;
mod adapters;
mod config;
mod models;

pub use actions::{answer_query, disk_floor, live, receive_pieces, repeat, retention, send_pieces, voices};
pub use adapters::refusal::Refusal;
pub use adapters::store::{approvals, deletes, home_time, recap_marks};
pub use adapters::{acme, clock, login_limit, password, tls, token, web_app};
pub use config::command_line;
pub use models::error::Error;
pub use models::{camera_key, name_id, piece_size, second_factor, signing};
