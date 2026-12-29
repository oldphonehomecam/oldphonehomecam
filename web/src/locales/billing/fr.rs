//! Cloud sign-up and billing in French.

use super::Billing;

pub const WORDS: Billing = Billing {
    title: "Démarrer votre forfait cloud",
    lead: "Premier mois gratuit une fois. Résiliable à tout moment dans le portail de facturation.",
    mode_label: "Comment allez-vous l’utiliser\u{a0}?",
    mode_cloud: "Faire tourner ma maison pour moi",
    mode_cloud_hint: "Les téléphones envoient directement vers le cloud. Sans ordinateur à la maison.",
    mode_linked: "Garder une copie de ma maison",
    mode_linked_hint: "Liez votre propre ordinateur de maison pour garder une copie hors de chez vous.",
    interval_label: "Facturation",
    monthly: "Mensuel — 3\u{a0}€ / mois (3\u{a0}$ / R$\u{a0}15)",
    yearly: "Annuel — 29\u{a0}€ / an (29\u{a0}$ / R$\u{a0}149)",
    email_label: "E-mail",
    email_needed: "Saisissez votre adresse e-mail.",
    trial_note: "Stripe affiche le prix exact dans votre devise avant confirmation.",
    go: "Continuer vers le paiement",
    opening: "Ouverture du paiement…",
    done_trial: "Merci\u{a0}! Votre mois gratuit a commencé.",
    done_paid: "Merci\u{a0}! Votre forfait cloud est actif.",
    done_detail: "Vos identifiants arrivent par e-mail. Vérifiez votre boîte de réception pour le mot de passe temporaire.",
    manage_billing: "Portail de facturation",
    manage_billing_hint: "Factures, moyen de paiement ou résilier votre forfait",
};
