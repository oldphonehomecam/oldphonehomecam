//! What the server says of the account: its plan, what it allows, what is used of it.

pub(crate) const READ_ONLY_GRACE_SECS: u64 = 30 * 86_400;

/// Cloud account plan & capability flags read from `/api/me`.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub(crate) struct AccountInfo {
    pub plan: String,
    pub watch_enabled: bool,
    pub cloud_enabled: bool,
    pub retention_days: u32,
    pub storage_bytes: u64,
    pub read_only_since: Option<u64>,
    pub email: String,
    pub storage_used: u64,
    /// watched and downloaded this month, and the most the plan allows
    pub egress_used: u64,
    pub egress_bytes: u64,
    /// the account has a password (none: it logs in with passkeys only)
    pub has_password: bool,
    /// times as "2:05 PM"; none: this server can't change it
    pub hour12: Option<bool>,
}

impl AccountInfo {
    pub(crate) fn from_me(me: &serde_json::Value) -> Self {
        let plan = me["plan"].as_str().unwrap_or("").to_string();
        let limits = &me["limits"];
        let watch_enabled = limits["watch_enabled"].as_bool().unwrap_or(true);
        let cloud_enabled = limits["cloud_enabled"].as_bool().unwrap_or(true);
        let retention_days = limits["retention_days"].as_u64().unwrap_or(0) as u32;
        let storage_bytes = limits["storage_bytes"].as_u64().unwrap_or(0);
        let read_only_since = me["read_only_since"].as_u64();
        let usage = |k: &str| me["usage"][k].as_u64().unwrap_or(0);
        Self {
            plan,
            watch_enabled,
            cloud_enabled,
            retention_days,
            storage_bytes,
            read_only_since,
            email: me["email"].as_str().unwrap_or_default().into(),
            storage_used: usage("storage_bytes"),
            egress_used: usage("egress_bytes"),
            egress_bytes: limits["egress_bytes"].as_u64().unwrap_or(0),
            has_password: me["has_password"].as_bool().unwrap_or(false),
            hour12: me["hour12"].as_bool(),
        }
    }

    pub(crate) fn is_read_only(&self) -> bool {
        self.plan == "read_only"
    }
}
