//! A ready-made camera's video (RTSP), read by ffmpeg.
//!
//! ffmpeg takes a login only inside the address, and a program's arguments are there for everyone on
//! the computer to see. So the address goes in through its input, as a list of one file. ffmpeg also
//! writes the address in its complaints: those are read here, and passed on without the login.

pub mod address;
#[cfg(test)]
mod address_tests;
pub mod complaints;
#[cfg(test)]
mod complaints_tests;
pub mod login;
#[cfg(test)]
mod login_tests;
pub mod source;
