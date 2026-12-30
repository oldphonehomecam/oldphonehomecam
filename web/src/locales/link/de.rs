//! Linking a home computer in German.

use super::Link;

pub const WORDS: Link = Link {
    title: "Heimcomputer verbinden",
    lead: "Gib den 8-stelligen Code ein, den dein Heimcomputer anzeigt.",
    linking_to: "Verbindet mit {email}",
    code_label: "Code",
    code_placeholder: "WXYZ-2345",
    code_hint: "Codes gelten 10 Minuten. Brauchst du einen neuen? Führe {cmd} auf dem Heimcomputer aus.",
    submit: "Dieses Zuhause verbinden",
    linking: "Verbindet…",
    linked_badge: "Verbunden",
    linked_title: "{home} ist verbunden",
    linked_detail: "Du kannst deine Kameras jetzt außerhalb des Heim-WLANs ansehen.",
    enter_code: "⚠ Gib den 8-stelligen Code von deinem Heimcomputer ein.",
    code_too_short: "⚠ Dieser Code ist zu kurz. Er sollte 8 Buchstaben und Zahlen haben (wie WXYZ-2345).",
    code_expired: "⚠ Dieser Code hat nicht funktioniert oder ist abgelaufen. Prüfe die Zeichen oder führe ./install.sh link erneut aus.",
    plan_limit: "⚠ Dieses Konto kann derzeit kein weiteres Zuhause verbinden.",
    plan_limit_web: "⚠ Dieses Konto kann derzeit kein weiteres Zuhause verbinden. Prüfe deinen Tarif in den Einstellungen.",
    open_settings: "Einstellungen öffnen",
    back_to_cameras: "Zurück zu deinen Kameras",
    not_cloud_title: "Über deine Kontoseite verbinden",
    not_cloud_detail: "Öffne die von {cmd} angezeigte Adresse, um diesen Heimcomputer zu verbinden.",
    link_home: "Heimcomputer verbinden",
};
