//! The home's computers.

use super::Computers;

pub const WORDS: Computers = Computers {
    compare_code: "Acceptez-le seulement s’il affiche le code {code}.",
    copy_up_to_date: " · copie à jour",
    copying_to_go: " · copie en cours, reste {n}",
    free: " · {size} libres",
    home_computers: "Ordinateurs de la maison",
    is_the_main_computer_now: "{name} est maintenant l’ordinateur principal.",
    joined: "{name} est maintenant l’un des ordinateurs de la maison.",
    let_it_in: "Accepter",
    main_computer: "Ordinateur principal",
    main_computer_not_in_charge: "Ordinateur principal, en attente",
    main_hint: "Il s’occupe de tout quand il est allumé. Pour le remplacer, choisissez «\u{a0}Définir comme ordinateur principal\u{a0}» sur l’autre ordinateur.",
    make_it_the_main_computer: "Définir comme ordinateur principal",
    no: "Non",
    not_connected: "⚠ Hors ligne. Réessayez dans un instant.",
    offline: "{what} · Hors ligne · {value}",
    spare: "Secours",
    spare_hint: "Il garde une copie de tout et prend le relais quand l’ordinateur principal est éteint.",
    spare_in_charge: "Prend le relais pendant l’absence du principal",
    status: "{role}{copy}{space}",
    take_it_out: "Retirer",
    take_out_hint: "Une fois retiré, il garde ses vidéos, mais n’a plus accès à la maison.",
    that_didnt_work: "⚠ Cela n’a pas fonctionné\u{a0}: {value}.",
    turned_away: "Refusé.",
    wants_to_join: "{name} souhaite rejoindre la maison comme ordinateur supplémentaire.",
    was_taken_out: "{name} a été retiré.",
};
