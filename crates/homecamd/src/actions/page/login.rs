//! The owner's login on the home's own page.

use protocol::Reason;
use std::time::Duration;

use shared::clock::unix;
use shared::{password, second_factor, token};

use crate::actions::page::connection::Conn;
use crate::actions::state::this_computer::ThisComputer;
use crate::models::owner_login::LAN_LOGIN;

/// An owner's login that a browser keeps, like the server's cookie.
pub(crate) fn new_login(a: &ThisComputer) -> String {
    let token = token::token();
    let expires = unix() + 30 * 86400;
    let _ = a.store().settings().set(
        &format!("{LAN_LOGIN}{}", token::token_hash(&token)),
        &expires.to_string(),
    );
    token
}

/// Whether `bearer` is a valid, unexpired home owner login token.
pub(crate) fn valid_owner_token(a: &ThisComputer, bearer: &str) -> bool {
    let key = format!("{LAN_LOGIN}{}", token::token_hash(bearer.trim()));
    a.get(&key)
        .and_then(|e| e.parse::<u64>().ok())
        .is_some_and(|e| e > unix())
}

impl Conn {
    /// Check the owner password and optional 6-digit authenticator code (limited per address);
    /// returns the new login token when right, else why not.
    pub(crate) async fn login(&mut self, password: &str, code: &str) -> Result<String, Reason> {
        let computer = &self.computer;
        let ip = self.caller.ip();
        let seconds = computer.limiter.wait_s(ip);
        if seconds > 0 {
            return Err(Reason::Wait { seconds });
        }
        let ok = computer
            .get("owner")
            .is_some_and(|v| password::verify_password(&v, password));
        if !ok {
            computer.limiter.record(ip, false);
            tokio::time::sleep(Duration::from_millis(800)).await;
            return Err(Reason::WrongPassword {
                left: computer.limiter.left(ip),
            });
        }
        if let Some(secret) = computer.get("owner_totp").filter(|s| !s.is_empty()) {
            if code.trim().is_empty() {
                return Err(Reason::CodeNeeded);
            }
            if !second_factor::verify_totp(&secret, code, unix()) {
                computer.limiter.record(ip, false);
                tokio::time::sleep(Duration::from_millis(800)).await;
                return Err(Reason::WrongCode {
                    left: computer.limiter.left(ip),
                });
            }
        }
        computer.limiter.record(ip, true);
        self.owner = true;
        Ok(new_login(computer))
    }
}
