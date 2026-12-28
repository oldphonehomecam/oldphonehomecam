//! The main one, a spare, and both at once.

use std::time::Duration;

use crate::models::computers::{Beat, Standing};
use crate::services::home::main_computer::{leads, rank, ready, CAUGHT_UP};

#[test]
fn the_best_one_that_is_ready_is_in_charge() {
    let one = |main: bool, joined, ready, charge| Standing {
        rank: (!main, joined, format!("k-{joined}")),
        ready,
        charge,
    };
    let (now, later, patience) = (Duration::ZERO, Duration::from_secs(10), Duration::from_secs(10));
    let (main, spare) = (one(true, 1, true, true), one(false, 2, true, false));
    assert!(leads(&main, std::slice::from_ref(&spare), now, patience));
    assert!(!leads(&spare, std::slice::from_ref(&main), later, patience));
    // the main one is gone
    assert!(leads(&spare, &[], now, patience));
    assert!(
        !leads(&one(false, 2, false, false), &[], later, patience),
        "not before it is ready itself"
    );
    // and the next in line takes over, not both
    let third = one(false, 3, true, false);
    assert!(!leads(&third, std::slice::from_ref(&spare), later, patience));
    // back, but behind: the spare goes on until it has caught up
    let (back, busy) = (one(true, 1, false, false), one(false, 2, true, true));
    assert!(leads(&busy, std::slice::from_ref(&back), later, patience));
    assert!(!leads(&back, std::slice::from_ref(&busy), later, patience));
    let caught_up = one(true, 1, true, false);
    assert!(leads(&caught_up, std::slice::from_ref(&busy), now, patience));
    assert!(!leads(&busy, std::slice::from_ref(&caught_up), now, patience));
    // both just started: the main one gets a moment, not forever
    assert!(!leads(&spare, std::slice::from_ref(&back), now, patience));
    assert!(leads(&spare, std::slice::from_ref(&back), later, patience));
}

#[test]
fn ready_once_it_has_what_the_others_have() {
    let beat = |charge, behind| Beat {
        charge,
        behind,
        ..Beat::default()
    };
    let (in_charge, behind) = (beat(true, CAUGHT_UP + 1), beat(true, CAUGHT_UP));
    assert!(ready(true, false, &[(false, &in_charge)]), "in charge already");
    assert!(!ready(false, false, &[]), "alone, it waits a moment first");
    assert!(ready(false, true, &[]), "alone, then ready");
    assert!(
        !ready(false, true, &[(false, &behind)]),
        "not before it has their settings"
    );
    assert!(
        !ready(false, true, &[(true, &in_charge)]),
        "nor while it lacks much of the one in charge"
    );
    assert!(
        ready(false, false, &[(true, &behind), (true, &beat(false, 999))]),
        "a spare's backlog doesn't count"
    );
}

#[test]
fn the_main_one_comes_first_then_who_joined_first() {
    let mut line = [rank("k-b", "k-a", 1), rank("k-b", "k-c", 2), rank("k-b", "k-b", 3)];
    line.sort();
    assert_eq!(line.map(|r| r.2), ["k-b", "k-a", "k-c"]);
}
