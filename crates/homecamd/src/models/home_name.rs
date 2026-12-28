//! The home's name, as the names server gave it.

use std::path::PathBuf;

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

/// Where the ACME CA is: Let's Encrypt, or `ACME_DIRECTORY` (with `ACME_ROOT`) for tests.
#[derive(Clone)]
pub struct Ca {
    pub directory: String,
    pub root: Option<PathBuf>,
}
