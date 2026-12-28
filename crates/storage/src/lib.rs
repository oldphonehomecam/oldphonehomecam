//! The piece store of a home computer or a server: files under
//! `<root>/<home_id>/<camera>/YYYY/MM/DD/<piece file name>` (UTC) and a SQLite index that can be
//! rebuilt from the file names (`Store::rebuild`). The folder may be a network share, with the
//! index elsewhere (`Store::open_with`); `homecam.json` names the home it belongs to.
//!
//! Retention: keep everything until free disk space falls below the floor (the larger of 10% of
//! the disk and 20 GB), then delete the oldest video first (chunks, init segments, between-recording
//! stills), and recording pictures and records last. Each store applies it on its own; deletes are
//! never sent to other stores.
//!
//! A home with several computers (docs/ARCHITECTURE.md, Several home computers): what each other
//! computer still lacks of this store, and when each setting last changed, so that they end up
//! with the same recordings and settings. SQLite triggers keep both, whichever program of the home
//! writes (the home computer, the recaps). Nothing is kept while the home has one computer.

pub mod adapters;
pub mod models;

pub use adapters::error::{Error, Result};
pub use adapters::files::home_folder::{claim_folder, HOME_FILE};
pub use adapters::sqlite::{prepare_put::PreparedPiece, store::Store};
pub use models::{floor::*, safe_id::*, shared_settings::*};
pub use platform::disk_space;

// the paths from before; gone once everyone uses the flat ones
pub mod db {
    pub use crate::{claim_folder, default_floor, disk_space, safe_id, Error, PreparedPiece, Result, Store, HOME_FILE};
}
