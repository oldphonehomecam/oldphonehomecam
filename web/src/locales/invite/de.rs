//! Family invite acceptance in German.

use super::Invite;

pub const WORDS: Invite = Invite {
    card_title: "Du bist eingeladen, ein Zuhause anzusehen",
    card_body: "Familienmitglieder sehen Live- und gespeicherte Videos kostenlos. Melde dich an oder erstelle ein kostenloses Konto mit der E-Mail-Adresse, die diese Einladung erhalten hat.",
    google_helper: "Funktioniert für neue und bestehende Konten.",
    or_email: "oder per E-Mail",
    tab_login: "Anmelden",
    tab_signup: "Neues Konto",
    signup_email_hint: "Verwende dieselbe E-Mail-Adresse, an die die Einladung ging.",
    joining: "Trete dem Zuhause bei…",
    joining_detail: "Deine Einladung wird geprüft.",
    accepted_title: "Du kannst jetzt {home} ansehen",
    accepted_detail: "Live- und gespeicherte Videos von {home} erscheinen bei deinen Kameras.",
    invalid_title: "Dieser Einladungslink ist unvollständig",
    invalid_detail: "Öffne den Link aus deiner Einladungs-E-Mail noch einmal.",
    failed_title: "Einladung konnte nicht angenommen werden",
    wrong_or_expired: "Du bist als {email} angemeldet. Nutze die E-Mail-Adresse, die diese Einladung erhalten hat — oder bitte um eine neue, falls sie abgelaufen ist.",
    wrong_or_expired_plain: "Diese Einladung ist vielleicht abgelaufen oder ging an eine andere E-Mail-Adresse.",
    switch_account: "Abmelden und Konto wechseln",
    switched_notice: "Abgemeldet. Melde dich mit der E-Mail-Adresse an, die diese Einladung erhalten hat.",
    plan_inactive: "Das Cloud-Abo dieses Zuhauses ist gerade nicht aktiv. Bitte den Besitzer, sein Abo zu prüfen.",
    home_gone: "Dieses Zuhause gibt es nicht mehr.",
    limit_reached: "Dieses Zuhause hat das Limit von 20 Personen erreicht. Bitte den Besitzer, zuerst jemanden zu entfernen.",
};
