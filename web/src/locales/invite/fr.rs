//! Family invite acceptance in French.

use super::Invite;

pub const WORDS: Invite = Invite {
    card_title: "Vous êtes invité à regarder une maison",
    card_body: "Les proches regardent la vidéo en direct et enregistrée gratuitement. Connectez-vous ou créez un compte gratuit avec l’e-mail qui a reçu cette invitation.",
    google_helper: "Fonctionne pour les nouveaux comptes et ceux existants.",
    or_email: "ou par e-mail",
    tab_login: "Connexion",
    tab_signup: "Nouveau compte",
    signup_email_hint: "Utilisez la même adresse e-mail que celle qui a reçu l’invitation.",
    joining: "Accès à la maison…",
    joining_detail: "Vérification de votre invitation.",
    accepted_title: "Vous pouvez maintenant regarder {home}",
    accepted_detail: "Les vidéos en direct et enregistrées de {home} apparaîtront avec vos caméras.",
    invalid_title: "Ce lien d’invitation est incomplet",
    invalid_detail: "Ouvrez de nouveau le lien depuis votre e-mail d’invitation.",
    failed_title: "Impossible d’accepter cette invitation",
    wrong_or_expired: "Vous êtes connecté en tant que {email}. Utilisez l’e-mail qui a reçu cette invitation — ou demandez-en une nouvelle si elle a expiré.",
    wrong_or_expired_plain: "Cette invitation a peut-être expiré ou a été envoyée à une autre adresse e-mail.",
    switch_account: "Se déconnecter et changer de compte",
    switched_notice: "Déconnecté. Connectez-vous avec l’e-mail qui a reçu cette invitation.",
    plan_inactive: "Le forfait cloud de cette maison n’est pas actif en ce moment. Demandez au propriétaire de vérifier son forfait.",
    home_gone: "Cette maison n’existe plus.",
    limit_reached: "Cette maison a atteint la limite de 20 personnes. Demandez au propriétaire de retirer quelqu’un d’abord.",
};
