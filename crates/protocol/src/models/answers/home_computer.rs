//! What a home computer answers.

use serde::{Deserialize, Serialize};

use crate::models::not_in::NotIn;

/// `POST /api/setup`: the home has a name and an owner now.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct SetUp {
    /// the owner's login, for `Action::Resume`
    pub login: String,
    /// its pages on the home network
    pub urls: Vec<String>,
}

/// `GET /api/computers`: where the home's cameras may send.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct Computers {
    /// this one is in charge
    pub in_charge: bool,
    /// the one in charge first
    pub urls: Vec<String>,
}

/// `GET /api/status`: the home in a few numbers.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct HomeStatus {
    pub name: String,
    pub cameras: usize,
    pub online: usize,
    /// cameras the owner hasn't let in yet
    pub waiting: usize,
    pub in_charge: bool,
    /// this computer is becoming one of a home's computers
    pub joining: Option<Joining>,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum Joining {
    /// the owner compares this code on the home's page
    Code(String),
    /// it isn't in yet
    Why(NotIn),
}
