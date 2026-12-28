//! What the owner asks: a login, an action, a Wi-Fi camera.

use protocol::{Action, Msg, WifiAct};
use shared::clock::unix;
use shared::token;

use crate::actions::page::connection::Conn;
use crate::actions::page::login::LAN_LOGIN;
use crate::adapters::http::connection::Out;

impl Conn {
    /// The owner's login, resuming a login, or an owner action.
    pub(crate) async fn act(&mut self, id: u32, action: Action) {
        let r = match action {
            Action::Login { password } => match self.login(&password).await {
                // a login the browser keeps, like the server's cookie
                Ok(token) => return self.say(Msg::reply(id, Ok(serde_json::Value::String(token)))).await,
                Err(e) => Err(e),
            },
            Action::Resume { token } => {
                let key = format!("{LAN_LOGIN}{}", token::token_hash(&token));
                let ok = self
                    .computer
                    .get(&key)
                    .and_then(|e| e.parse::<u64>().ok())
                    .is_some_and(|e| e > unix());
                self.owner |= ok;
                if ok {
                    Ok(())
                } else {
                    Err("the owner login ended: log in again".to_string())
                }
            }
            _ if !self.owner => Err("the owner password is needed for this".to_string()),
            // answered once the camera plays it: the rest goes on meanwhile
            a @ Action::Say { .. } => {
                let (computer, tx) = (self.computer.clone(), self.tx.clone());
                tokio::spawn(async move {
                    let r = computer.act(a).await;
                    let _ = tx
                        .send(Out::Text(Msg::reply(id, r.map(|()| serde_json::Value::Null)).to_json()))
                        .await;
                });
                return;
            }
            a => self.computer.act(a).await,
        };
        self.say(Msg::reply(id, r.map(|()| serde_json::Value::Null))).await;
    }

    /// The owner about Wi-Fi cameras: at home only, since it carries a camera's login. Looking takes
    /// a while: the rest goes on meanwhile.
    pub(crate) async fn wifi(&self, id: u32, what: WifiAct) {
        let refused = if !self.owner {
            Some("the owner password is needed for this")
        } else if !self.lan {
            Some("Wi-Fi cameras are added at home, on the home's Wi-Fi")
        } else {
            None
        };
        if let Some(why) = refused {
            return self.say(Msg::reply(id, Err(why.into()))).await;
        }
        let (computer, tx) = (self.computer.clone(), self.tx.clone());
        tokio::spawn(async move {
            let r = crate::actions::wifi::act::act(&computer, what).await;
            let _ = tx.send(Out::Text(Msg::reply(id, r).to_json())).await;
        });
    }
}
