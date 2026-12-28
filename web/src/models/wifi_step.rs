//! The steps to add a Wi-Fi camera.

use domain::{WifiLogin, WifiView};

#[derive(Clone, PartialEq)]
pub(crate) enum WifiStep {
    Pick,
    Login { address: String, name: String },
    Name { views: Vec<WifiView>, login: WifiLogin },
    Done { id: String, names: Vec<String> },
}
