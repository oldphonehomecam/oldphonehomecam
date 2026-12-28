//! An account's plan, and what it allows.

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "snake_case")]
pub enum Plan {
    /// the homes' own computers only
    #[default]
    Free,
    Basic,
    Plus,
    /// it ended: what is there can still be watched and downloaded, for a while
    ReadOnly,
}

impl Plan {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Free => "free",
            Self::Basic => "basic",
            Self::Plus => "plus",
            Self::ReadOnly => "read_only",
        }
    }

    pub fn parse(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "free" => Some(Self::Free),
            "basic" => Some(Self::Basic),
            "plus" => Some(Self::Plus),
            "read_only" | "readonly" => Some(Self::ReadOnly),
            _ => None,
        }
    }

    /// Somebody pays for it now.
    pub const fn paid(self) -> bool {
        matches!(self, Self::Basic | Self::Plus)
    }
}

#[allow(clippy::struct_excessive_bools, reason = "each says one thing a plan allows")]
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct PlanLimits {
    pub storage_bytes: u64,
    /// watched and downloaded in a month
    pub egress_bytes: u64,
    pub retention_days: u32,
    pub cloud_enabled: bool,
    pub upload_enabled: bool,
    pub watch_enabled: bool,
    pub live_enabled: bool,
}
