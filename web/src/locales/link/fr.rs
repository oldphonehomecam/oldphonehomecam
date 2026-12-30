//! Linking a home computer in French.

use super::Link;

pub const WORDS: Link = Link {
    title: "Lier un ordinateur de maison",
    lead: "Saisissez le code à 8\u{a0}caractères affiché sur votre ordinateur de maison.",
    linking_to: "Liaison avec {email}",
    code_label: "Code",
    code_placeholder: "WXYZ-2345",
    code_hint: "Les codes durent 10\u{a0}minutes. Besoin d’un nouveau\u{a0}? Lancez {cmd} sur l’ordinateur de maison.",
    submit: "Lier cette maison",
    linking: "Liaison…",
    linked_badge: "Liée",
    linked_title: "{home} est liée",
    linked_detail: "Vous pouvez maintenant regarder vos caméras hors du Wi-Fi de la maison.",
    enter_code: "⚠ Saisissez le code à 8\u{a0}caractères affiché sur votre ordinateur de maison.",
    code_too_short: "⚠ Ce code semble trop court. Il doit contenir 8\u{a0}lettres et chiffres (comme WXYZ-2345).",
    code_expired: "⚠ Ce code n’a pas fonctionné ou a expiré. Vérifiez les caractères ou relancez ./install.sh link.",
    plan_limit: "⚠ Ce compte ne peut pas lier d’autre maison pour le moment.",
    plan_limit_web: "⚠ Ce compte ne peut pas lier d’autre maison pour le moment. Vérifiez votre formule dans Réglages.",
    open_settings: "Ouvrir les réglages",
    back_to_cameras: "Retour à vos caméras",
    not_cloud_title: "Liez depuis votre page de compte",
    not_cloud_detail: "Ouvrez l’adresse affichée par {cmd} pour relier cet ordinateur de maison.",
    link_home: "Lier un ordinateur de maison",
};
