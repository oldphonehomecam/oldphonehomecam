//! The home computer: the home's store. Browser cameras and viewers on the home network use its own page
//! (`page`); this machine's camera and phones send to it the same way. With a server, it keeps an
//! outgoing link to it (`cloud`): every piece goes there too, and outside viewers watch through it.
//!
//! Next to this folder:
//!
//! - `page`: its page on the home network, the browser connections, and the home's video files
//! - `cloud`: the link to the server
//! - `computers`: the home's other computers, when it has several: one is in charge
//! - `wifi`: ready-made cameras on the network, which this computer records

pub mod addresses;
pub mod camera_joins;
pub mod command;
pub mod delete_recording;
pub mod facts;
pub mod health;
pub mod in_charge;
pub mod keep_name;
pub mod limits;
pub mod open_home;
pub mod owner_acts;
pub mod pull_video;
pub mod recognise;
pub mod run;
pub mod tell_camera;
pub mod tell_cloud;
pub mod this_computer;
pub mod viewers;
pub mod watch_live;
