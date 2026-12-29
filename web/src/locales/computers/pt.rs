//! The home's computers.

use super::Computers;

pub const WORDS: Computers = Computers {
    compare_code: "Só aceite se ele mostrar o código {code}.",
    copy_up_to_date: " · cópia em dia",
    copying_to_go: " · copiando, faltam {n}",
    free: " · {size} livres",
    home_computers: "Computadores de casa",
    is_the_main_computer_now: "{name} agora é o computador principal.",
    joined: "{name} agora é um dos computadores de casa.",
    let_it_in: "Aceitar",
    main_computer: "Computador principal",
    main_computer_not_in_charge: "Computador principal, fora do controle agora",
    main_hint: "Ele cuida de tudo quando está ligado. Para colocar outro no lugar, escolha “Tornar computador principal” no outro computador.",
    make_it_the_main_computer: "Tornar computador principal",
    no: "Não",
    not_connected: "⚠ Sem conexão. Tente de novo em instantes.",
    offline: "{what} · Offline · {value}",
    spare: "Reserva",
    spare_hint: "Guarda uma cópia de tudo e assume quando o computador principal está desligado.",
    spare_in_charge: "No controle enquanto o principal está offline",
    status: "{role}{copy}{space}",
    take_it_out: "Retirar",
    take_out_hint: "Se retirar o computador, ele mantém os vídeos que tem e perde o acesso à casa.",
    that_didnt_work: "⚠ Não deu certo: {value}.",
    turned_away: "Pedido recusado.",
    wants_to_join: "{name} quer entrar como outro computador de casa.",
    was_taken_out: "{name} foi retirado.",
};
