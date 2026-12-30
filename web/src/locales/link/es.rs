//! Linking a home computer in Spanish.

use super::Link;

pub const WORDS: Link = Link {
    title: "Vincular una computadora del hogar",
    lead: "Ingresa el código de 8 caracteres que muestra la computadora de tu hogar.",
    linking_to: "Vinculando con {email}",
    code_label: "Código",
    code_placeholder: "WXYZ-2345",
    code_hint: "Los códigos duran 10 minutos. ¿Necesitas uno nuevo? Ejecuta {cmd} en la computadora del hogar.",
    submit: "Vincular este hogar",
    linking: "Vinculando…",
    linked_badge: "Vinculado",
    linked_title: "{home} ya está vinculado",
    linked_detail: "Ahora puedes ver tus cámaras fuera del Wi-Fi de casa.",
    enter_code: "⚠ Ingresa el código de 8 caracteres de la computadora de tu hogar.",
    code_too_short: "⚠ Ese código parece demasiado corto. Debe tener 8 letras y números (como WXYZ-2345).",
    code_expired: "⚠ Ese código no funcionó o ya venció. Revisa los caracteres o ejecuta ./install.sh link de nuevo.",
    plan_limit: "⚠ Esta cuenta no puede vincular otro hogar en este momento.",
    plan_limit_web: "⚠ Esta cuenta no puede vincular otro hogar en este momento. Revisa tu plan en Ajustes.",
    open_settings: "Abrir Ajustes",
    back_to_cameras: "Volver a tus cámaras",
    not_cloud_title: "Vincula desde la página de tu cuenta",
    not_cloud_detail: "Abre la dirección que muestra {cmd} para conectar esta computadora del hogar.",
    link_home: "Vincular una computadora del hogar",
};
