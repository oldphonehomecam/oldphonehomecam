//! What ffmpeg says of a camera on the network.

use std::io::{BufRead, BufReader};
use std::process::ChildStderr;
use std::sync::Arc;
use std::thread;

use domain::WifiLogin;

use crate::actions::camera::seen::Seen;
use crate::models::rtsp::complaints;

/// What ffmpeg says of a camera on the network: noted when it's what is wrong, and passed on without
/// the login.
pub(crate) fn listen(said: ChildStderr, login: &WifiLogin, seen: &Arc<Seen>) -> thread::JoinHandle<()> {
    let (login, seen) = (login.clone(), seen.clone());
    thread::spawn(move || {
        for line in BufReader::new(said).split(b'\n').map_while(Result::ok) {
            let line = String::from_utf8_lossy(&line);
            if let Some(t) = complaints::trouble(&line) {
                seen.wrong(t);
            }
            eprintln!("{}", complaints::hide(&line, &login));
        }
    })
}
