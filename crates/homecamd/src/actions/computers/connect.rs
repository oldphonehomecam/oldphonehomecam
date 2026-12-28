//! Calls a computer of this home, or of the home to join.

use std::net::SocketAddr;
use std::sync::Arc;

use protocol::computer::{code, signed, ComputerMsg, VERSION};
use shared::{camera_key, token, Error};
use tokio_tungstenite::tungstenite::Message as TMsg;

use crate::actions::computers::talk::connection::talk;
use crate::actions::home::this_computer::ThisComputer;
use crate::adapters::computers::wire::{wire, HELLO};
use crate::adapters::http::connection::{In, Out};

/// Connect to a computer of this home at `at`: the one with `key`, or (joining) whoever is there.
pub(crate) async fn connect(computer: &Arc<ThisComputer>, at: SocketAddr, key: Option<&str>) -> Result<(), Error> {
    let me = &computer.computers;
    // any certificate: the key's signature over it is what counts, below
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
        .map_err(|_| "it doesn't answer")?
        .map_err(|e| match e {
            tokio_tungstenite::tungstenite::Error::Http(r) if r.status() == 404 => {
                Error::from("its homecam is older than this one: update that computer first (./install.sh there)")
            }
            e => e.into(),
        })?;
    let certificate = home.seen.lock().expect("seen lock").clone();
    let mut w = wire(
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
    let mine = token::token();
    let commit = domain::hash(mine.as_bytes());
    w.say(&ComputerMsg::Hello {
        version: VERSION,
        home_id: computer.home_id.clone(),
        key: me.key.public.clone(),
        name: me.name.clone(),
        commit: commit.clone(),
        port: me.port.ok_or("no HTTPS page")?,
    });
    let (theirs, nonce, sig) = match w.next(HELLO).await? {
        ComputerMsg::Challenge { key, nonce, sig, .. } => (key, nonce, sig),
        ComputerMsg::Refused { why } => return Err(why.into()),
        _ => return Err("no challenge".into()),
    };
    if key.is_some_and(|k| k != theirs) {
        return Err("another computer answers there".into());
    }
    if !camera_key::camera_proof_ok(&theirs, &signed("other", &commit, &nonce, &certificate), &sig) {
        return Err("its key did not check out: something sits between the two computers".into());
    }
    w.say(&ComputerMsg::Proof {
        sig: me.key.sign(&signed("dialer", &commit, &nonce, &certificate))?,
        nonce: mine.clone(),
    });
    let member = key.is_some();
    match w.next(HELLO).await? {
        ComputerMsg::In => {}
        // it doesn't know this one any more
        ComputerMsg::Waiting if member => {
            computer.thrown_out();
            return Ok(());
        }
        ComputerMsg::Waiting => {
            let digits = code(&me.key.public, &theirs, &mine, &nonce);
            eprintln!("homecamd: asked to join the home. On its page, the owner lets this computer in if it shows the code {digits}");
            *me.joining.lock().expect("joining lock") = Ok(digits);
            loop {
                match w.next(HELLO).await? {
                    ComputerMsg::Waiting => {}
                    ComputerMsg::In => break,
                    ComputerMsg::Refused { why } => {
                        let _ = computer.store.lock().expect("store lock").set("out", "1");
                        return Err(why.into());
                    }
                    _ => return Err("no answer".into()),
                }
            }
        }
        ComputerMsg::Refused { why } => return Err(why.into()),
        _ => return Err("no answer".into()),
    }
    if !member {
        computer.store.lock().expect("store lock").start_over()?;
    }
    talk(computer, &camera_key::camera_id(&theirs), w).await;
    Ok(())
}
