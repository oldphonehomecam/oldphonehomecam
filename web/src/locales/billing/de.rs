//! Cloud sign-up and billing in German.

use super::Billing;

pub const WORDS: Billing = Billing {
    title: "Cloud-Abo starten",
    lead: "Erster Monat einmalig kostenlos. Jederzeit im Abrechnungsportal kündbar.",
    mode_label: "Wie möchtest du es nutzen?",
    mode_cloud: "Mein Zuhause für mich betreiben",
    mode_cloud_hint: "Handys senden direkt in die Cloud. Kein Heimcomputer nötig.",
    mode_linked: "Eine Kopie meines Zuhauses behalten",
    mode_linked_hint: "Verbinde deinen eigenen Heimcomputer für eine Kopie außer Haus.",
    interval_label: "Abrechnung",
    monthly: "Monatlich — 3 € / Monat (3 US$ / R$ 15)",
    yearly: "Jährlich — 29 € / Jahr (29 US$ / R$ 149)",
    email_label: "E-Mail",
    email_needed: "Gib deine E-Mail-Adresse ein.",
    trial_note: "Stripe zeigt den genauen Preis in deiner Währung, bevor du bestätigst.",
    go: "Weiter zur Zahlung",
    opening: "Zahlung wird geöffnet…",
    done_trial: "Danke! Dein kostenloser Monat hat begonnen.",
    done_paid: "Danke! Dein Cloud-Abo ist aktiv.",
    done_detail: "Dein Zugang ist unterwegs per E-Mail. Schau in dein Postfach nach dem vorläufigen Passwort.",
    manage_billing: "Abrechnungsportal",
    manage_billing_hint: "Rechnungen, Zahlungsmittel oder Abo kündigen",
};
