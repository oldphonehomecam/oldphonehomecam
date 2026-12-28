//! One download at a time, and waiting that never hangs.

use crate::services::one_download::{Downloads, Turn};
use futures::FutureExt;

fn first(d: &Downloads<u32>, key: &str) -> crate::services::one_download::Ticket<u32> {
    match d.ask(key) {
        Turn::Download(t) => t,
        Turn::Wait(_) => panic!("{key} should be downloaded by this asker"),
    }
}

#[test]
fn who_asks_while_it_is_on_its_way_gets_the_same_answer() {
    let d = Downloads::new();
    let ticket = first(&d, "a");
    let Turn::Wait(answer) = d.ask("a") else {
        panic!("a second download of a")
    };
    let Turn::Download(other) = d.ask("b") else {
        panic!("b waits for a")
    };
    ticket.finish(&7);
    assert_eq!(answer.now_or_never(), Some(Ok(7)));
    drop(other);
    // once it came, a later ask downloads again (the cache is the caller's)
    assert!(matches!(d.ask("a"), Turn::Download(_)));
}

#[test]
fn a_download_given_up_lets_the_waiting_ask_again() {
    let d = Downloads::new();
    let ticket = first(&d, "a");
    let Turn::Wait(answer) = d.ask("a") else {
        panic!("a second download of a")
    };
    drop(ticket);
    assert!(matches!(answer.now_or_never(), Some(Err(_))));
    assert!(matches!(d.ask("a"), Turn::Download(_)));
}
