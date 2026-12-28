//! The home's computers.

use super::Computers;

pub const WORDS: Computers = Computers {
    compare_code: "Acceptez-le seulement s’il affiche le code {code}.",
    copy_up_to_date: " · copie à jour",
    copying_to_go: " · copie en cours, reste {n}",
    free: " · {size} libres",
    home_computers: "Ordinateurs de la maison",
    in_charge_while_the_main: "Prend le relais pendant l’absence du principal",
    is_one_of_the_homes: "{name} est maintenant l’un des ordinateurs de la maison.",
    is_the_main_computer_now: "{name} est maintenant l’ordinateur principal.",
    it_does_everything_whenever_its: "Il s’occupe de tout quand il est allumé. Pour le remplacer, choisissez «\u{a0}Définir comme ordinateur principal\u{a0}» sur l’autre ordinateur.",
    it_keeps_a_copy_of: "Il garde une copie de tout et prend le relais quand l’ordinateur principal est éteint.",
    let_it_in: "Accepter",
    main_computer: "Ordinateur principal",
    main_computer_not_in_charge: "Ordinateur principal, en attente",
    make_it_the_main_computer: "Définir comme ordinateur principal",
    no: "Non",
    not_connected_try_again_in: "⚠ Hors ligne. Réessayez dans un instant.",
    offline: "{what} · Hors ligne · {value}",
    spare: "Secours",
    status: "{role}{copy}{space}",
    take_it_out: "Retirer",
    taken_out_it_keeps_the: "Une fois retiré, il garde ses vidéos, mais n’a plus accès à la maison.",
    that_didnt_work: "⚠ Cela n’a pas fonctionné\u{a0}: {value}.",
    turned_away: "Refusé.",
    wants_to_join_as_another: "{name} souhaite rejoindre la maison comme ordinateur supplémentaire.",
    was_taken_out: "{name} a été retiré.",
};
