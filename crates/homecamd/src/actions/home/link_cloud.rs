//! Links this home computer to an account on the cloud by showing a short code (`./install.sh link`).

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::Deserialize;
use shared::command_line::{die, opt_env};
use shared::Error;

use crate::adapters::names::server::post;
use crate::adapters::open_store::open_store;
use crate::config::computer::usage::COMPUTER_USAGE;
use crate::config::store::{home_id, store_dir};

const DEFAULT_CLOUD: &str = "https://app.oldphonehomecam.com";

#[derive(Deserialize)]
struct Started {
    code: String,
    poll_token: String,
    link_url: String,
}

#[derive(Deserialize)]
struct Polled {
    status: String,
    home_id: Option<String>,
    home_name: Option<String>,
    computer_token: Option<String>,
    signing_key: Option<String>,
}

pub(crate) async fn run_link(args: &[String]) -> Result<(), Error> {
    let (mut server, mut write_path) = (
        opt_env("CLOUD_URL").unwrap_or_else(|| DEFAULT_CLOUD.to_string()),
        None::<PathBuf>,
    );
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--server" => server = it.next().ok_or("--server needs a URL")?.clone(),
            "--write" => write_path = Some(PathBuf::from(it.next().ok_or("--write needs a path")?)),
            other => return Err(format!("unknown option: {other}").into()),
        }
    }
    let server = server.trim().trim_end_matches('/').to_string();
    let ca = opt_env("SERVER_CA").map(PathBuf::from);
    let current_id = home_id(COMPUTER_USAGE);
    let st = open_store(&store_dir(COMPUTER_USAGE));
    let name = st.settings().value("home_name").unwrap_or_else(|| "Home".into());
    let tz = jiff::tz::TimeZone::system().iana_name().unwrap_or("UTC").to_string();
    let start_body = serde_json::json!({ "home_id": current_id, "name": name, "tz": tz }).to_string();
    let started: Started = serde_json::from_str(&post(&server, "/api/link/start", &start_body, ca.as_deref()).await?)?;
    eprintln!("\nOpen {} and enter:\n\n    {}\n", started.link_url, started.code);
    eprintln!("Waiting for you to link this home (valid for 10 minutes)...");

    let poll_body = serde_json::json!({ "poll_token": started.poll_token }).to_string();
    loop {
        tokio::time::sleep(Duration::from_secs(3)).await;
        let polled: Polled = serde_json::from_str(&post(&server, "/api/link/poll", &poll_body, ca.as_deref()).await?)?;
        if polled.status == "linked" {
            let (hid, hname, tok, key) = (
                polled.home_id.ok_or("missing home_id")?,
                polled.home_name.unwrap_or_else(|| name.clone()),
                polled.computer_token.ok_or("missing computer_token")?,
                polled.signing_key.ok_or("missing signing_key")?,
            );
            let mut lines = format!("CLOUD_URL={server}\nCOMPUTER_TOKEN={tok}\nCLOUD_SIGNING_KEY={key}\n");
            if hid != current_id {
                let _ = writeln!(lines, "HOME_ID={hid}");
            }
            if let Some(p) = write_path {
                write_secret(&p, lines.as_bytes())?;
            } else {
                print!("{lines}");
            }
            eprintln!("Linked {hname}.");
            return Ok(());
        }
    }
}

pub(crate) fn cli_link(args: &[String]) {
    if let Err(e) = shared::command_line::runtime().block_on(run_link(args)) {
        die(&e.to_string());
    }
}

fn write_secret(path: &Path, bytes: &[u8]) -> Result<(), Error> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("env.tmp");
    #[cfg(unix)]
    {
        use std::io::Write as _;
        use std::os::unix::fs::OpenOptionsExt as _;
        let mut f = std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(&tmp)?;
        f.write_all(bytes)?;
    }
    #[cfg(not(unix))]
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}
