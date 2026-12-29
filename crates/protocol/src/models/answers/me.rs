//! `GET /api/me`: whom this browser talks to, and as whom.

use serde::{Deserialize, Serialize};

use crate::models::answers::plan::{Plan, PlanLimits};

#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
#[serde(tag = "who", rename_all = "snake_case")]
pub enum Me {
    /// a home's own computer answers: anyone on its Wi-Fi may watch
    AtHome {
        /// the home has no owner password yet, so any camera here joins
        no_owner: bool,
        /// this browser is on that computer itself, and may set the home up
        setup: bool,
        /// linked to a cloud account with its Ed25519 signing key ("Log in with your account")
        #[serde(default)]
        cloud_login: bool,
        /// the home password also requires a 6-digit authenticator code
        #[serde(default)]
        has_totp: bool,
    },
    /// the cloud answers, and nobody is logged in
    LoggedOut,
    /// the cloud answers, to this account
    Account(Box<MyAccount>),
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct MyAccount {
    pub account_id: String,
    pub email: String,
    pub plan: Plan,
    pub limits: PlanLimits,
    pub usage: Usage,
    /// the plan ended then (unix seconds)
    pub read_only_since: Option<u64>,
    /// it logs in with a password, not only with passkeys
    pub has_password: bool,
    /// logged in with the temporary password: nothing else works before the person chose their own
    pub must_change_password: bool,
    /// times as "2:05 PM", not "14:05"
    pub hour12: bool,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct Usage {
    pub storage_bytes: u64,
    /// watched and downloaded this month
    pub egress_bytes: u64,
}

impl Me {
    pub const fn at_home(&self) -> bool {
        matches!(self, Self::AtHome { .. })
    }

    pub fn account(&self) -> Option<&MyAccount> {
        match self {
            Self::Account(account) => Some(account),
            _ => None,
        }
    }

    pub fn must_change_password(&self) -> bool {
        self.account().is_some_and(|account| account.must_change_password)
    }

    /// Logged in to the cloud, and through with the temporary password.
    pub fn logged_in(&self) -> bool {
        self.account().is_some_and(|account| !account.must_change_password)
    }
}
