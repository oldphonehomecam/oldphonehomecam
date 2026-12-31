//! AI assistants (MCP) in German.

use super::Mcp;

pub const WORDS: Mcp = Mcp {
    title: "KI-Assistenten (MCP)",
    intro: "Claude, Cursor oder einen anderen MCP-Client verbinden",
    privacy: "Über MCP abgerufene Bilder werden an den verbundenen KI-Assistenten gesendet. Videos verlassen den Server nie.",
    endpoint_label: "MCP-Serveradresse:",
    label_field: "Token-Name",
    label_placeholder: "Claude Desktop",
    allow_pair: "Neue Kameras koppeln erlauben",
    create: "Token erstellen",
    creating: "Wird erstellt…",
    created_hint: "Wird nur einmal angezeigt — jetzt kopieren.",
    copy: "Kopieren",
    copied: "Kopiert",
    limit_reached: "Sie haben bereits 5 aktive Tokens. Widerrufen Sie eines für ein neues.",
    empty: "Noch keine aktiven Tokens.",
    load_failed: "⚠ Tokens konnten nicht geladen werden.",
    create_failed: "⚠ Token konnte nicht erstellt werden: {reason}",
    revoke_failed: "⚠ Token konnte nicht widerrufen werden: {reason}",
    scope_read: "Nur lesen",
    scope_pair: "Lesen + koppeln",
    created_on: "Erstellt am {date}",
    used_on: "Zuletzt genutzt am {date}",
    never_used: "Nie genutzt",
    revoke: "Widerrufen",
    revoking: "Wird widerrufen…",
    revoke_confirm: "{label} widerrufen? Jeder KI-Assistent mit diesem Token verliert sofort den Zugriff.",
    setup_guide: "Einrichtungsanleitung",
};
