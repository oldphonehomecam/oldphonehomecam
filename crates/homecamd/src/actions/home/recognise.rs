//! Recognising what moves is another program's work (`homecamd-recognition`): a model that fails must not
//! take the cameras' connections with it. The home computer starts it while a camera wants it, and stops
//! it when none does. Homes installed without it don't offer it.

use std::path::Path;
use std::time::Duration;

use crate::actions::state::this_computer::ThisComputer;
use crate::adapters::programs::recognition;

pub(crate) fn wanted(computer: &ThisComputer) -> bool {
    let cameras = computer
        .store
        .lock()
        .expect("store lock")
        .cameras(&computer.home_id)
        .unwrap_or_default();
    cameras.iter().any(|c| c.settings.recognise)
}

/// Keep the program running while a camera wants it. It stops with this future.
pub(crate) async fn keep_looking(computer: &ThisComputer, index: Option<&Path>) {
    let Some(see) = recognition() else { return };
    let mut looker: Option<tokio::process::Child> = None;
    let mut rest_until: Option<tokio::time::Instant> = None;
    loop {
        if !wanted(computer) {
            if looker.take().is_some() {
                eprintln!("homecamd: no camera wants to know what moves any more");
            }
            rest_until = None;
            // Sleep with zero SQLite polling until a camera's settings change
            computer.sight_changed.notified().await;
            continue;
        }
        let running = matches!(looker.as_mut().map(tokio::process::Child::try_wait), Some(Ok(None)));
        if !running {
            let now = tokio::time::Instant::now();
            if rest_until.is_none_or(|until| now >= until) {
                if looker.is_some() {
                    eprintln!("homecamd: homecamd-recognition ended; starting it again");
                }
                let root = computer.store_root.clone();
                let mut cmd = tokio::process::Command::new(&see);
                // it needs the store, and none of the home computer's secrets
                cmd.env_remove("COMPUTER_TOKEN")
                    .env("STORE_DIR", root)
                    .env("HOME_ID", &computer.home_id)
                    .env("END_WITH_PARENT", "1")
                    .stdin(std::process::Stdio::piped())
                    .kill_on_drop(true);
                if let Some(index) = index {
                    cmd.env("INDEX_FILE", index);
                }
                looker = cmd
                    .spawn()
                    .inspect_err(|e| eprintln!("homecamd: homecamd-recognition: {e}"))
                    .ok();
                // a minute until the next restart attempt if it crashes
                rest_until = Some(now + Duration::from_secs(60));
            }
        }
        tokio::select! {
            () = tokio::time::sleep(Duration::from_secs(5)) => {}
            () = computer.sight_changed.notified() => {}
        }
    }
}
