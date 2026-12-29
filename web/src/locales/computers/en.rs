//! The home's computers.

use super::Computers;

pub const WORDS: Computers = Computers {
    compare_code: "Let it in only if it shows the code {code}.",
    copy_up_to_date: " · copy up to date",
    copying_to_go: " · copying, {n} to go",
    free: " · {size} free",
    home_computers: "Home computers",
    is_the_main_computer_now: "{name} is the main computer now.",
    joined: "{name} is one of the home's computers now.",
    let_it_in: "Let it in",
    main_computer: "Main computer",
    main_computer_not_in_charge: "Main computer, not in charge now",
    main_hint: "It does everything whenever it's on. To put another one in its place, choose “Make it the main computer” there.",
    make_it_the_main_computer: "Make it the main computer",
    no: "No",
    not_connected: "⚠ Not connected. Try again in a moment.",
    offline: "{what} · Offline · {value}",
    spare: "Spare",
    spare_hint: "It keeps a copy of everything, and takes over when the main computer is off.",
    spare_in_charge: "In charge while the main one is away",
    status: "{role}{copy}{space}",
    take_it_out: "Take it out",
    take_out_hint: "Taken out, it keeps the videos it has and can't open the home any more.",
    that_didnt_work: "⚠ That didn't work: {value}.",
    turned_away: "Turned away.",
    wants_to_join: "{name} wants to join as another home computer.",
    was_taken_out: "{name} was taken out.",
};
