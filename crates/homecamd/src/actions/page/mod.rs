//! The home computer's own page on the home network: the web app, and `/ws/view`, where browser cameras
//! and viewers talk to it. Anyone on the home network may watch and add a camera (which then waits
//! for the owner's approval); the owner's actions need the owner password. From outside the home
//! network, cameras are refused and viewing needs the owner password.

pub mod account_login;
pub mod come_in;
pub mod connection;
pub mod elsewhere;
pub mod files;
pub mod from_camera;
pub mod from_owner;
pub mod from_viewer;
pub mod login;
pub mod owner_security;
pub mod routes;
pub mod serve;
pub mod serve_browser;
pub mod set_up;
pub mod status;
pub mod view;
