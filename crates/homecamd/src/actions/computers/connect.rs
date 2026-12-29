//! Calls a computer of this home, or of the home to join.

use std::net::SocketAddr;
use std::sync::Arc;

use protocol::computer::{code, ComputerMsg};
use shared::{camera_key, Error};
use tokio_tungstenite::tungstenite::Message as TMsg;

use crate::actions::computers::prove::introduce;
use crate::actions::computers::talk::connection::talk;
use crate::actions::state::this_computer::ThisComputer;
use crate::adapters::computers::wire::{wire, Wire, HELLO};
use crate::adapters::http::connection::{In, Out};

/// Connect to a computer of this home at `at`: the one with `key`, or (joining) whoever is there.
pub(crate) async fn connect(computer: &Arc<ThisComputer>, at: SocketAddr, key: Option<&str>) -> Result<(), Error> {
    let (mut w, certificate) = open(at).await?;
    let (theirs, mine, nonce) = introduce(computer, &mut w, key, &certificate).await?;
    let member = key.is_some();
    let digits = code(&computer.computers.key.public, &theirs, &mine, &nonce);
    if !let_in(computer, &mut w, member, digits).await? {
        return Ok(());
    }
    if !member {
        computer.store().changes().start_over()?;
    }
    talk(computer, &camera_key::camera_id(&theirs), w).await;
    Ok(())
}

/// Opens a connection to the computer at `at`, and the certificate it showed.
async fn open(at: SocketAddr) -> Result<(Wire, String), Error> {
    // any certificate: the key's signature over it is what counts
    let home = recorder::Pinned::new(vec![]);
    let connector = tokio_tungstenite::Connector::Rustls(home.config());
    let ask = tokio_tungstenite::connect_async_tls_with_config(
        format!("wss://{at}/ws/computer"),
        None,
        false,
        Some(connector),
    );
    let (ws, _) = tokio::time::timeout(HELLO, ask)
        .await
        .map_err(|_| "it doesn't answer")??;
    let certificate = home.seen.lock().expect("seen lock").clone();
    let w = wire(
        ws,
        |m| match m {
            Out::Text(t) => TMsg::Text(t.into()),
            Out::Binary(b) => TMsg::Binary(b),
        },
        TMsg::Close(None),
        |m| match m {
            TMsg::Text(t) => Some(In::Text(t.to_string())),
            TMsg::Binary(b) => Some(In::Binary(b)),
            _ => None,
        },
    );
    Ok((w, certificate))
}

/// Waits to be let in: a `member` of the home is at once, one joining once the owner says yes to `digits`.
/// False when the home no longer knows this one.
async fn let_in(computer: &ThisComputer, w: &mut Wire, member: bool, digits: String) -> Result<bool, Error> {
    match w.next(HELLO).await? {
        ComputerMsg::In => Ok(true),
        // it doesn't know this one any more
        ComputerMsg::Waiting if member => {
            computer.thrown_out();
            Ok(false)
        }
        ComputerMsg::Waiting => {
            eprintln!(
                "homecamd: asked to join the home. On its page, the owner lets this computer in if it shows the \
                 code {digits}"
            );
            *computer.computers.joining.lock().expect("joining lock") = Ok(digits);
            loop {
                match w.next(HELLO).await? {
                    ComputerMsg::Waiting => {}
                    ComputerMsg::In => return Ok(true),
                    ComputerMsg::Refused { why } => {
                        let _ = computer.store().settings().set("out", "1");
                        return Err(why.into());
                    }
                    _ => return Err("no answer".into()),
                }
            }
        }
        ComputerMsg::Refused { why } => Err(why.into()),
        _ => Err("no answer".into()),
    }
}
