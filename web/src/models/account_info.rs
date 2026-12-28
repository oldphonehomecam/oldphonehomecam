//! What the cloud says of the account: its plan, what it allows, what is used of it.

use protocol::answers::{Me, Plan, PlanLimits};

pub(crate) const READ_ONLY_GRACE_SECS: u64 = 30 * 86_400;

/// The account behind the page; on the home's own page there is none, and nothing is limited.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub(crate) struct AccountInfo {
    /// none: at home
    pub plan: Option<Plan>,
    pub limits: PlanLimits,
    pub read_only_since: Option<u64>,
    pub email: String,
    pub storage_used: u64,
    /// watched and downloaded this month
    pub egress_used: u64,
    /// the account has a password (none: it logs in with passkeys only)
    pub has_password: bool,
    /// times as "2:05 PM"; none: the home's page can't change it
    pub hour12: Option<bool>,
}

impl From<&Me> for AccountInfo {
    fn from(me: &Me) -> Self {
        let Some(account) = me.account() else {
            return Self::default();
        };
        Self {
            plan: Some(account.plan),
            limits: account.limits,
            read_only_since: account.read_only_since,
            email: account.email.clone(),
            storage_used: account.usage.storage_bytes,
            egress_used: account.usage.egress_bytes,
            has_password: account.has_password,
            hour12: Some(account.hour12),
        }
    }
}

impl AccountInfo {
    pub(crate) fn is_read_only(&self) -> bool {
        self.plan == Some(Plan::ReadOnly)
    }
}
