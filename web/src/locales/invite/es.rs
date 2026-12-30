//! Family invite acceptance in Spanish.

use super::Invite;

pub const WORDS: Invite = Invite {
    card_title: "Te invitaron a ver un hogar",
    card_body: "Los familiares ven el video en vivo y guardado gratis. Inicia sesión o crea una cuenta gratis con el correo que recibió esta invitación.",
    google_helper: "Sirve para cuentas nuevas y existentes.",
    or_email: "o usa tu correo",
    tab_login: "Entrar",
    tab_signup: "Nueva cuenta",
    signup_email_hint: "Usa el mismo correo electrónico que recibió la invitación.",
    joining: "Uniéndote al hogar…",
    joining_detail: "Revisando tu invitación.",
    accepted_title: "Ya puedes ver {home}",
    accepted_detail: "El video en vivo y guardado de {home} aparecerá junto a tus cámaras.",
    invalid_title: "Este enlace de invitación está incompleto",
    invalid_detail: "Abre de nuevo el enlace desde el correo de invitación.",
    failed_title: "No se pudo aceptar esta invitación",
    wrong_or_expired: "Iniciaste sesión como {email}. Usa el correo que recibió esta invitación — o pide una nueva si ya venció.",
    wrong_or_expired_plain: "Esta invitación puede haber vencido o fue enviada a otro correo electrónico.",
    switch_account: "Cerrar sesión y cambiar cuenta",
    switched_notice: "Sesión cerrada. Inicia sesión con el correo que recibió esta invitación.",
    plan_inactive: "El plan en la nube de este hogar no está activo ahora. Pide al dueño que revise su plan.",
    home_gone: "Este hogar ya no existe.",
    limit_reached: "Este hogar llegó al límite de 20 personas. Pide al dueño que quite a alguien primero.",
};
