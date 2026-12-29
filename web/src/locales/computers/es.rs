//! The home's computers.

use super::Computers;

pub const WORDS: Computers = Computers {
    compare_code: "Déjala entrar solo si muestra el código {code}.",
    copy_up_to_date: " · copia al día",
    copying_to_go: " · copiando, {n} por copiar",
    free: " · {size} libres",
    home_computers: "Computadoras de casa",
    is_the_main_computer_now: "{name} ahora es la computadora principal.",
    joined: "{name} ya es una de las computadoras de casa.",
    let_it_in: "Dejarla entrar",
    main_computer: "Computadora principal",
    main_computer_not_in_charge: "Computadora principal, no a cargo ahora",
    main_hint: "Se encarga de todo siempre que está encendida. Para poner otra en su lugar, elige “Hacerla la computadora principal” en esa computadora.",
    make_it_the_main_computer: "Hacerla la computadora principal",
    no: "No",
    not_connected: "⚠ Sin conexión. Intenta de nuevo en un momento.",
    offline: "{what} · Sin conexión · {value}",
    spare: "Respaldo",
    spare_hint: "Guarda una copia de todo y toma el relevo cuando la computadora principal está apagada.",
    spare_in_charge: "A cargo mientras la principal no está",
    status: "{role}{copy}{space}",
    take_it_out: "Quitarla",
    take_out_hint: "Si la quitas, conserva los videos que tiene y ya no puede abrir la casa.",
    that_didnt_work: "⚠ Eso no funcionó: {value}.",
    turned_away: "Rechazada.",
    wants_to_join: "{name} quiere unirse como otra computadora de casa.",
    was_taken_out: "Se quitó {name}.",
};
