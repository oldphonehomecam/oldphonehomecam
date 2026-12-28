//! The home's name, as the names server gave it.

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Name {
    pub id: String,
    pub secret: String,
    /// e.g. `home.example.com`
    pub zone: String,
}

impl Name {
    /// `<id>.<zone>`: what every page name of this home ends with.
    pub fn domain(&self) -> String {
        format!("{}.{}", self.id, self.zone)
    }
}
