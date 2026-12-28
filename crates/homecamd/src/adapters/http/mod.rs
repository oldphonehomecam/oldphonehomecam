//! What the home's page needs of HTTP.

pub mod browser;
#[cfg(test)]
mod browser_tests;
pub mod connection;
#[cfg(feature = "embed-web")]
pub mod embedded_web;
pub mod waiting_page;
