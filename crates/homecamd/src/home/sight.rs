//! Recognising what moves is another program's work (`homecamd-see`): a model that fails must not
//! take the cameras' connections with it. The agent starts it while a camera wants it, and stops
//! it when none does. Homes installed without it don't offer it.

use std::path::{Path, PathBuf};
use std::time::Duration;

use super::agent::Agent;

/// The program, next to this one.
pub(super) fn program() -> Option<PathBuf> {
    let see = std::env::current_exe().ok()?.with_file_name("homecamd-see");
    see.exists().then_some(see)
}

fn wanted(agent: &Agent) -> bool {
    let cameras = agent.store.lock().expect("store lock").cameras(&agent.site).unwrap_or_default();
    cameras.iter().any(|c| c.settings.recognise)
}

/// Keep the program running while a camera wants it. It stops with this future.
pub(super) async fn keep_looking(agent: &Agent, index: Option<&Path>) {
    let mut looker: Option<tokio::process::Child> = None;
    let mut every = tokio::time::interval(Duration::from_secs(5));
    let mut rest = 0;
    loop {
        every.tick().await;
        let Some(see) = program().filter(|_| wanted(agent)) else {
            if looker.take().is_some() {
                eprintln!("homecamd: no camera wants to know what moves any more");
            }
            continue;
        };
        if matches!(looker.as_mut().map(tokio::process::Child::try_wait), Some(Ok(None))) {
            continue;
        }
        if rest > 0 {
            rest -= 1;
            continue;
        }
        if looker.is_some() {
            eprintln!("homecamd: homecamd-see ended; starting it again");
        }
        let root = agent.store.lock().expect("store lock").root().to_path_buf();
        let mut cmd = tokio::process::Command::new(see);
        // it needs the store, and none of the agent's secrets
        cmd.env_remove("AGENT_TOKEN").env("STORE_DIR", root).env("SITE", &agent.site).kill_on_drop(true);
        if let Some(index) = index {
            cmd.env("INDEX_FILE", index);
        }
        looker = cmd.spawn().inspect_err(|e| eprintln!("homecamd: homecamd-see: {e}")).ok();
        // a minute until the next start
        rest = 12;
    }
}
