//! The home computer's command line.

use std::time::Duration;

use shared::password;

use crate::actions::home::link_cloud::cli_link;
use crate::actions::home::run::run;
use crate::adapters::mdns::find::find;
use crate::adapters::open_store::open_store;
use crate::adapters::programs::end_with_parent;
use crate::adapters::terminal::read_password;
use crate::config::computer::settings::Config;
use crate::config::computer::usage::COMPUTER_USAGE;
use crate::config::store::store_dir;

/// Command-line entrypoint for the `computer` role (`homecamd computer`).
pub fn cli_main(args: &[String]) {
    use shared::command_line::{die, runtime};
    match args.first().map(String::as_str) {
        Some("password") => {
            let pw = read_password();
            let st = open_store(&store_dir(COMPUTER_USAGE));
            st.settings()
                .set("owner", &password::hash_password(&pw))
                .unwrap_or_else(|e| die(&e.to_string()));
            // setting a password at the computer also turns off any lost authenticator code
            let _ = st.settings().delete("owner_totp");
            eprintln!(
                "homecamd computer: owner password set on this home computer (restart it to apply to open connections)"
            );
        }
        Some("name") => {
            let name = args[1..].join(" ");
            let name = name.trim();
            if name.is_empty() || name.chars().count() > 60 {
                die("give the home a name of 1 to 60 characters");
            }
            let st = open_store(&store_dir(COMPUTER_USAGE));
            st.settings()
                .set("home_name", name)
                .unwrap_or_else(|e| die(&e.to_string()));
            eprintln!("homecamd computer: this home is now named {name:?}");
        }
        Some("rejoin") => {
            let st = open_store(&store_dir(COMPUTER_USAGE));
            st.settings().delete("out").unwrap_or_else(|e| die(&e.to_string()));
            eprintln!("homecamd computer: asks to join again once restarted");
        }
        Some("find") => {
            for h in find(Duration::from_secs(4)).unwrap_or_else(|e| die(&e)) {
                println!("{}\t{}\t{}", h.home_id, h.at, h.name);
            }
        }
        Some("link") => cli_link(&args[1..]),
        None => {
            end_with_parent(|| std::process::exit(0));
            if let Err(e) = runtime().block_on(run(Config::from_env())) {
                die(&e.to_string());
            }
        }
        _ => die(COMPUTER_USAGE),
    }
}
