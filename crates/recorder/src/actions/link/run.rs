//! Keeps the camera connected to its home until it stops.

use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Duration;

use crate::actions::link::connection::connection;
use crate::actions::shared::Shared;
use crate::models::endpoint::endpoint;
use crate::models::link_state::LinkState;

/// Runs until the camera stops.
/// `sh.computer` may hold several addresses (space-separated, e.g. the home computer's addresses the server
/// gave): each failed try moves to the next. The device may change them while it runs (the home
/// found at a new address).
pub(crate) fn run(sh: &Arc<Shared>) {
    let stopped = || sh.stop.load(Ordering::Relaxed);
    let mut i = 0;
    while !stopped() {
        let computer = sh
            .computer
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone();
        let addrs: Vec<&str> = computer.split_whitespace().filter(|a| endpoint(a).is_ok()).collect();
        let wait = match addrs.get(i % addrs.len().max(1)) {
            None => {
                sh.set_link(LinkState::Away {
                    detail: "no address for the home computer".into(),
                });
                10
            }
            Some(addr) => match connection(sh, addr) {
                Ok(w) => w,
                Err(e) => {
                    i += 1;
                    sh.set_link(LinkState::Away { detail: e });
                    10
                }
            },
        };
        {
            let mut r = sh.rec();
            r.out.live = None;
            r.set_live(false);
        }
        for _ in 0..wait * 10 {
            if stopped() {
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }
    sh.set_link(LinkState::Connecting);
}
