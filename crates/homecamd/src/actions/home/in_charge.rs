//! What only the computer in charge of the home does.

use std::future::Future;

use crate::actions::state::this_computer::ThisComputer;

/// Run `job` whenever this computer is in charge of the home, and stop it when it isn't.
pub(crate) async fn while_in_charge<F: Future<Output = ()>>(computer: &ThisComputer, mut job: impl FnMut() -> F) {
    let mut charge = computer.computers.charge.subscribe();
    while charge.wait_for(|c| *c).await.is_ok() {
        tokio::select! {
            // a job that ended is done until the next time
            () = async { job().await; std::future::pending().await } => {}
            _ = charge.wait_for(|c| !*c) => {}
        }
    }
}
