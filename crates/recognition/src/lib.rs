//! What moved: a person, a pet, a bird or a vehicle (docs/ARCHITECTURE.md, Recognising what
//! moved). A small model looks only at the part of a picture that the detector saw moving, and
//! what it finds counts only where something moved: someone asleep on the sofa isn't why the
//! curtain was recorded. Here: a picture in, labels out. The program is `bin/homecamd-recognition.rs`.

pub mod actions;
pub mod adapters;
pub mod config;
pub mod models;
pub mod services;

pub use actions::{look::look, recognise_recordings::recognise_recordings, try_picture::try_picture};
pub use adapters::model::{file::file as model_file, file::NAME as MODEL_NAME, run::Model, Error};
pub use config::settings::{ends_with_parent, model_url, Settings};
pub use models::picture::{Area, Picture};
pub use services::{parts::parts, sightings::SURE};
