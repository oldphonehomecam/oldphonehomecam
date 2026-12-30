//! Family invite acceptance in Portuguese.

use super::Invite;

pub const WORDS: Invite = Invite {
    card_title: "Você recebeu um convite para ver uma casa",
    card_body: "Familiares veem o vídeo ao vivo e salvo de graça. Entre ou crie uma conta grátis com o e-mail que recebeu este convite.",
    google_helper: "Funciona para contas novas e existentes.",
    or_email: "ou use seu e-mail",
    tab_login: "Entrar",
    tab_signup: "Nova conta",
    signup_email_hint: "Use o mesmo e-mail que recebeu o convite.",
    joining: "Entrando na casa…",
    joining_detail: "Conferindo seu convite.",
    accepted_title: "Agora você pode ver {home}",
    accepted_detail: "Os vídeos ao vivo e salvos de {home} vão aparecer junto às suas câmeras.",
    invalid_title: "Este link de convite está incompleto",
    invalid_detail: "Abra o link novamente no e-mail do convite.",
    failed_title: "Não foi possível aceitar este convite",
    wrong_or_expired: "Você entrou como {email}. Use o e-mail que recebeu este convite — ou peça um novo se tiver expirado.",
    wrong_or_expired_plain: "Este convite pode ter expirado ou foi enviado para outro endereço de e-mail.",
    switch_account: "Sair e trocar de conta",
    switched_notice: "Você saiu. Entre com o e-mail que recebeu este convite.",
    plan_inactive: "O plano na nuvem desta casa não está ativo agora. Peça ao dono da casa para conferir o plano.",
    home_gone: "Esta casa não está mais aqui.",
    limit_reached: "Esta casa chegou ao limite de 20 pessoas. Peça ao dono para remover alguém antes.",
};
