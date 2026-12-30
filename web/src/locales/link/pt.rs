//! Linking a home computer in Portuguese.

use super::Link;

pub const WORDS: Link = Link {
    title: "Vincular um computador da casa",
    lead: "Digite o código de 8 caracteres mostrado no computador da sua casa.",
    linking_to: "Vinculando a {email}",
    code_label: "Código",
    code_placeholder: "WXYZ-2345",
    code_hint: "Os códigos duram 10 minutos. Precisa de um novo? Execute {cmd} no computador da casa.",
    submit: "Vincular esta casa",
    linking: "Vinculando…",
    linked_badge: "Vinculada",
    linked_title: "{home} está vinculada",
    linked_detail: "Agora você pode ver suas câmeras fora do Wi-Fi de casa.",
    enter_code: "⚠ Digite o código de 8 caracteres do computador da sua casa.",
    code_too_short: "⚠ Esse código parece curto demais. Ele deve ter 8 letras e números (como WXYZ-2345).",
    code_expired: "⚠ Esse código não funcionou ou expirou. Confira os caracteres ou execute ./install.sh link de novo.",
    plan_limit: "⚠ Esta conta não pode vincular outra casa agora.",
    plan_limit_web: "⚠ Esta conta não pode vincular outra casa agora. Confira seu plano em Ajustes.",
    open_settings: "Abrir Ajustes",
    back_to_cameras: "Voltar às suas câmeras",
    not_cloud_title: "Vincule pela página da sua conta",
    not_cloud_detail: "Abra o endereço mostrado por {cmd} para conectar este computador da casa.",
    link_home: "Vincular um computador da casa",
};
