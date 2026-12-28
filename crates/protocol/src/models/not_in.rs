//! Why a computer isn't one of the home's.

use serde::{Deserialize, Serialize};
use std::fmt::{Display, Formatter, Result};

#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
#[serde(tag = "code", rename_all = "snake_case")]
pub enum NotIn {
    /// it just started
    Looking,
    NoHomeFound,
    /// the two have different versions of homecam
    OtherVersion,
    OtherHome,
    /// its key didn't check out
    Unproven,
    /// only the computer in charge lets others in
    AskTheOneInCharge,
    OwnerSaidNo,
    /// the owner took it out
    Removed,
    /// the connection failed
    Failed {
        detail: String,
    },
}

impl std::error::Error for NotIn {}

impl Display for NotIn {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        f.write_str(match self {
            Self::Looking => "looking for the home",
            Self::NoHomeFound => "can't find the home on this network yet: is its computer on?",
            Self::OtherVersion => "the two computers have different versions of homecam: update both",
            Self::OtherHome => "that is another home",
            Self::Unproven => "its key did not check out: something may sit between the two computers",
            Self::AskTheOneInCharge => "this isn't the computer in charge: ask that one",
            Self::OwnerSaidNo => "the owner didn't let it in",
            Self::Removed => "the owner took this computer out of the home",
            Self::Failed { detail } => detail,
        })
    }
}
