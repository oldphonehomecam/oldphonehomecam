//! AI assistants (MCP) in English.

use super::Mcp;

pub const WORDS: Mcp = Mcp {
    title: "AI assistants (MCP)",
    intro: "Connect Claude, Cursor, or another MCP client",
    privacy: "Pictures fetched through MCP are sent to the AI assistant you connect. Video never leaves the server.",
    endpoint_label: "MCP server address:",
    label_field: "Token name",
    label_placeholder: "Claude Desktop",
    allow_pair: "Allow pairing new cameras",
    create: "Create token",
    creating: "Creating…",
    created_hint: "Shown once — copy this token now.",
    copy: "Copy",
    copied: "Copied",
    limit_reached: "You already have 5 active tokens. Revoke one to make another.",
    empty: "No active tokens yet.",
    load_failed: "⚠ Couldn't load tokens.",
    create_failed: "⚠ Couldn't create token: {reason}",
    revoke_failed: "⚠ Couldn't revoke token: {reason}",
    scope_read: "Read only",
    scope_pair: "Read + pair",
    created_on: "Created {date}",
    used_on: "Last used {date}",
    never_used: "Never used",
    revoke: "Revoke",
    revoking: "Revoking…",
    revoke_confirm: "Revoke {label}? Any AI assistant using it will lose access right away.",
    setup_guide: "Setup guide",
};
