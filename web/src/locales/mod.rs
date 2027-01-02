//! What the web app says, in five languages, and how it says dates and numbers.
// a word's key says what the text is for, and may start or end with its area's name (account_12_hour_clock)
#![allow(clippy::struct_field_names)]

pub mod account;
pub mod alerts;
pub mod auth;
pub mod billing;
pub mod camera_health;
pub mod camera_page;
pub mod camera_settings;
pub mod camera_trouble;
pub mod computers;
pub mod dates;
pub mod day;
pub mod de;
pub mod en;
pub mod errors;
pub mod es;
pub mod family;
pub mod fill;
#[cfg(test)]
mod fill_tests;
pub mod fr;
pub mod health;
pub mod invite;
pub mod lang;
pub mod language;
#[cfg(test)]
mod language_tests;
pub mod link;
pub mod login;
pub mod mcp;
pub mod page;
pub mod pair;
pub mod place;
pub mod playback;
pub mod preference;
pub mod pt;
pub mod reasons;
pub mod recap;
pub mod retention;
pub mod saved;
pub mod settings;
pub mod settings_page;
pub mod setup;
pub mod shared;
pub mod start;
pub mod talk;
pub mod tiles;
pub mod video_file;
pub mod view;
pub mod watch;
pub mod wifi;
pub mod words;

pub use fill::{fill, rich, whole};
pub use language::{lang, saved, set_language, w};
