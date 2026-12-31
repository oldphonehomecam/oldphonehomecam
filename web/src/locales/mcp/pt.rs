//! AI assistants (MCP) in Brazilian Portuguese.

use super::Mcp;

pub const WORDS: Mcp = Mcp {
    title: "Assistentes de IA (MCP)",
    intro: "Conecte Claude, Cursor ou outro cliente MCP",
    privacy: "As fotos buscadas via MCP são enviadas ao assistente de IA que você conectar. Os vídeos nunca saem do servidor.",
    endpoint_label: "Endereço do servidor MCP:",
    label_field: "Nome do token",
    label_placeholder: "Claude Desktop",
    allow_pair: "Permitir parear novas câmeras",
    create: "Criar token",
    creating: "Criando…",
    created_hint: "Mostrado só uma vez — copie este token agora.",
    copy: "Copiar",
    copied: "Copiado",
    limit_reached: "Você já tem 5 tokens ativos. Revogue um para criar outro.",
    empty: "Nenhum token ativo ainda.",
    load_failed: "⚠ Não foi possível carregar os tokens.",
    create_failed: "⚠ Não foi possível criar o token: {reason}",
    revoke_failed: "⚠ Não foi possível revogar o token: {reason}",
    scope_read: "Somente leitura",
    scope_pair: "Leitura + parear",
    created_on: "Criado em {date}",
    used_on: "Último uso em {date}",
    never_used: "Nunca usado",
    revoke: "Revogar",
    revoking: "Revogando…",
    revoke_confirm: "Revogar {label}? Qualquer assistente de IA usando este token perderá acesso na hora.",
    setup_guide: "Guia de configuração",
};
