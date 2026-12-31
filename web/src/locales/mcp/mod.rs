//! AI assistants (MCP) token management in Settings.

pub mod de;
pub mod en;
pub mod es;
pub mod fr;
pub mod pt;

pub struct Mcp {
    pub title: &'static str,
    pub intro: &'static str,
    pub privacy: &'static str,
    pub endpoint_label: &'static str,
    pub label_field: &'static str,
    pub label_placeholder: &'static str,
    pub allow_pair: &'static str,
    pub create: &'static str,
    pub creating: &'static str,
    pub created_hint: &'static str,
    pub copy: &'static str,
    pub copied: &'static str,
    pub limit_reached: &'static str,
    pub empty: &'static str,
    pub load_failed: &'static str,
    pub create_failed: &'static str,
    pub revoke_failed: &'static str,
    pub scope_read: &'static str,
    pub scope_pair: &'static str,
    pub created_on: &'static str,
    pub used_on: &'static str,
    pub never_used: &'static str,
    pub revoke: &'static str,
    pub revoking: &'static str,
    pub revoke_confirm: &'static str,
    pub setup_guide: &'static str,
}
