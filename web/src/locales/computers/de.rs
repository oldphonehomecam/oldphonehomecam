//! The home's computers.

use super::Computers;

pub const WORDS: Computers = Computers {
    compare_code: "Lass ihn nur rein, wenn er den Code {code} zeigt.",
    copy_up_to_date: " · Kopie aktuell",
    copying_to_go: " · kopiert, noch {n}",
    free: " · {size} frei",
    home_computers: "Computer zu Hause",
    is_the_main_computer_now: "{name} ist jetzt der Hauptcomputer.",
    joined: "{name} gehört jetzt zu den Computern zu Hause.",
    let_it_in: "Reinlassen",
    main_computer: "Hauptcomputer",
    main_computer_not_in_charge: "Hauptcomputer, gerade nicht aktiv",
    main_hint: "Er übernimmt alles, sobald er an ist. Um einen anderen an seine Stelle zu setzen, wähle dort „Zum Hauptcomputer machen“.",
    make_it_the_main_computer: "Zum Hauptcomputer machen",
    no: "Nein",
    not_connected: "⚠ Nicht verbunden. Versuche es gleich noch einmal.",
    offline: "{what} · Offline · {value}",
    spare: "Ersatz",
    spare_hint: "Er behält eine Kopie von allem und übernimmt, wenn der Hauptcomputer aus ist.",
    spare_in_charge: "Übernimmt, solange der Hauptcomputer aus ist",
    status: "{role}{copy}{space}",
    take_it_out: "Entfernen",
    take_out_hint: "Nach dem Entfernen behält er seine Videos, kann dein Zuhause aber nicht mehr öffnen.",
    that_didnt_work: "⚠ Das hat nicht geklappt: {value}.",
    turned_away: "Abgelehnt.",
    wants_to_join: "{name} möchte als weiterer Computer zu Hause beitreten.",
    was_taken_out: "{name} wurde entfernt.",
};
