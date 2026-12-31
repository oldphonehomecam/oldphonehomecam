//! AI assistants (MCP) in French.

use super::Mcp;

pub const WORDS: Mcp = Mcp {
    title: "Assistants IA (MCP)",
    intro: "Connecter Claude, Cursor ou un autre client MCP",
    privacy: "Les images récupérées via MCP sont envoyées à l’assistant IA connecté. Les vidéos ne quittent jamais le serveur.",
    endpoint_label: "Adresse du serveur MCP :",
    label_field: "Nom du jeton",
    label_placeholder: "Claude Desktop",
    allow_pair: "Autoriser l’association de nouvelles caméras",
    create: "Créer un jeton",
    creating: "Création…",
    created_hint: "Affiché une seule fois — copiez ce jeton maintenant.",
    copy: "Copier",
    copied: "Copié",
    limit_reached: "Vous avez déjà 5 jetons actifs. Révoquez-en un pour en créer un autre.",
    empty: "Aucun jeton actif pour le moment.",
    load_failed: "⚠ Impossible de charger les jetons.",
    create_failed: "⚠ Impossible de créer le jeton : {reason}",
    revoke_failed: "⚠ Impossible de révoquer le jeton : {reason}",
    scope_read: "Lecture seule",
    scope_pair: "Lecture + association",
    created_on: "Créé le {date}",
    used_on: "Dernière utilisation le {date}",
    never_used: "Jamais utilisé",
    revoke: "Révoquer",
    revoking: "Révocation…",
    revoke_confirm: "Révoquer {label} ? Tout assistant IA qui l’utilise perdra immédiatement l’accès.",
    setup_guide: "Guide de configuration",
};
