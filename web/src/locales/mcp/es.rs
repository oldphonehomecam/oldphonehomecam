//! AI assistants (MCP) in Spanish.

use super::Mcp;

pub const WORDS: Mcp = Mcp {
    title: "Asistentes de IA (MCP)",
    intro: "Conecta Claude, Cursor u otro cliente MCP",
    privacy: "Las fotos obtenidas por MCP se envían al asistente de IA que conectes. Los vídeos nunca salen del servidor.",
    endpoint_label: "Dirección del servidor MCP:",
    label_field: "Nombre del token",
    label_placeholder: "Claude Desktop",
    allow_pair: "Permitir emparejar nuevas cámaras",
    create: "Crear token",
    creating: "Creando…",
    created_hint: "Se muestra solo una vez: copia este token ahora.",
    copy: "Copiar",
    copied: "Copiado",
    limit_reached: "Ya tienes 5 tokens activos. Revoca uno para crear otro.",
    empty: "Todavía no hay tokens activos.",
    load_failed: "⚠ No se pudieron cargar los tokens.",
    create_failed: "⚠ No se pudo crear el token: {reason}",
    revoke_failed: "⚠ No se pudo revocar el token: {reason}",
    scope_read: "Solo lectura",
    scope_pair: "Lectura + emparejar",
    created_on: "Creado el {date}",
    used_on: "Último uso el {date}",
    never_used: "Nunca usado",
    revoke: "Revocar",
    revoking: "Revocando…",
    revoke_confirm: "¿Revocar {label}? Cualquier asistente de IA que lo use perderá el acceso al instante.",
    setup_guide: "Guía de configuración",
};
