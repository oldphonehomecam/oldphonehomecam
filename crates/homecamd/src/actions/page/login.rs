//! The owner's login on the home's own page.

use protocol::Reason;
use std::time::Duration;

use shared::clock::unix;
use shared::{password, token};

use crate::actions::home::this_computer::ThisComputer;
use crate::actions::page::connection::Conn;

/// kv prefix of LAN owner logins (token hash -> expiry, unix seconds)
pub(crate) const LAN_LOGIN: &str = "lan_login:";

/// An owner's login that a browser keeps, like the server's cookie.
pub(crate) fn new_login(a: &ThisComputer) -> String {
    let token = token::token();
    let expires = unix() + 30 * 86400;
    let _ = a.store.lock().expect("store lock").set(
        &format!("{LAN_LOGIN}{}", token::token_hash(&token)),
        &expires.to_string(),
    );
    token
}

impl Conn {
    /// Check the owner password (slowly when wrong, and limited per address); the new login's
    /// token when right, else why not.
    pub(crate) async fn login(&mut self, password: &str) -> Result<String, Reason> {
        let computer = &self.computer;
        let ip = self.caller.ip();
        let seconds = computer.limiter.wait_s(ip);
        if seconds > 0 {
            return Err(Reason::Wait { seconds });
        }
        let ok = computer
            .get("owner")
            .is_some_and(|v| password::verify_password(&v, password));
        computer.limiter.record(ip, ok);
        if !ok {
            tokio::time::sleep(Duration::from_millis(800)).await;
            return Err(Reason::WrongPassword {
                left: computer.limiter.left(ip),
            });
        }
        self.owner = true;
        Ok(new_login(computer))
    }
}
