//! How the home is doing, sent to the server for the health page outside: now, once a minute, and when a
//! camera comes or goes (after a home computer restart they reconnect within seconds).

use std::sync::Arc;
use std::time::Duration;

use protocol::Msg;
use tokio::sync::mpsc;
use tokio::task::JoinHandle;

use crate::actions::state::this_computer::ThisComputer;
use crate::adapters::cloud::connect::LinkOut;

/// Reports the home's health on `tx` until the link is gone.
pub(crate) fn report_health(computer: Arc<ThisComputer>, tx: mpsc::Sender<LinkOut>) -> JoinHandle<()> {
    tokio::spawn(async move {
        loop {
            if tx
                .send(LinkOut::Text(Msg::Health(computer.health()).to_json()))
                .await
                .is_err()
            {
                break;
            }
            tokio::select! {
                () = tokio::time::sleep(Duration::from_secs(60)) => {}
                () = computer.health_changed.notified() => {}
            }
        }
    })
}
