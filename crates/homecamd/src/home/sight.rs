//! Recognising what moves is another program's work (`homecamd-see`): a model that fails must not
//! take the cameras' connections with it. The agent starts it while a camera wants it, and stops
//! it when none does. Homes installed without it don't offer it.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Duration;

use super::agent::Agent;

/// The program, next to this one (checked once).
pub(super) fn program() -> Option<PathBuf> {
    static PATH: OnceLock<Option<PathBuf>> = OnceLock::new();
    PATH.get_or_init(|| crate::common::program("see")).clone()
}

fn wanted(agent: &Agent) -> bool {
    let cameras = agent.store.lock().expect("store lock").cameras(&agent.site).unwrap_or_default();
    cameras.iter().any(|c| c.settings.recognise)
}

/// Keep the program running while a camera wants it. It stops with this future.
pub(super) async fn keep_looking(agent: &Agent, index: Option<&Path>) {
    let Some(see) = program() else { return };
    let mut looker: Option<tokio::process::Child> = None;
    let mut rest_until: Option<tokio::time::Instant> = None;
    loop {
        if !wanted(agent) {
            if looker.take().is_some() {
                eprintln!("homecamd: no camera wants to know what moves any more");
            }
            rest_until = None;
            // Sleep with zero SQLite polling until a camera's settings change
            agent.sight_changed.notified().await;
            continue;
        }
        let running = matches!(looker.as_mut().map(tokio::process::Child::try_wait), Some(Ok(None)));
        if !running {
            let now = tokio::time::Instant::now();
            if rest_until.is_none_or(|until| now >= until) {
                if looker.is_some() {
                    eprintln!("homecamd: homecamd-see ended; starting it again");
                }
                let root = agent.store_root.clone();
                let mut cmd = tokio::process::Command::new(&see);
                // it needs the store, and none of the agent's secrets
                cmd.env_remove("AGENT_TOKEN").env("STORE_DIR", root).env("SITE", &agent.site).env("END_WITH_PARENT", "1").stdin(std::process::Stdio::piped()).kill_on_drop(true);
                if let Some(index) = index {
                    cmd.env("INDEX_FILE", index);
                }
                looker = cmd.spawn().inspect_err(|e| eprintln!("homecamd: homecamd-see: {e}")).ok();
                // a minute until the next restart attempt if it crashes
                rest_until = Some(now + Duration::from_secs(60));
            }
        }
        tokio::select! {
            () = tokio::time::sleep(Duration::from_secs(5)) => {}
            () = agent.sight_changed.notified() => {}
        }
    }
}
