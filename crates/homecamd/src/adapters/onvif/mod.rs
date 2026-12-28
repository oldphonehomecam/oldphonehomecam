//! Ready-made cameras on the network, by the standard most of them speak (ONVIF): which there are
//! (WS-Discovery, a question everyone on the network hears), and where a camera's video is (SOAP over
//! HTTP, with the login as a digest, never in the open).

pub mod ask;
#[cfg(test)]
mod fake_camera;
pub mod find;
#[cfg(test)]
mod find_tests;
pub mod login;
#[cfg(test)]
mod login_tests;
pub mod profiles;
#[cfg(test)]
mod profiles_tests;
pub mod streams;
#[cfg(test)]
mod streams_tests;
pub mod xml;
