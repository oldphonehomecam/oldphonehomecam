//! The main one, a spare, and both at once.

use std::time::Duration;

use crate::models::computers::Standing;
use crate::services::home::main_computer::leads;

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
