//! Keeps a camera's recorder running, and notes what it says is wrong.

use std::path::PathBuf;
use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;

use domain::WifiTrouble;
use shared::clock::now_ms;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::sync::watch;

use crate::actions::state::this_computer::ThisComputer;
use crate::adapters::programs::homecamd;
use crate::adapters::wifi::cameras::FILE;

/// Keep a camera's recorder running, and note what it says is wrong with the camera, until told to
/// stop.
pub(crate) async fn record(
    computer: Arc<ThisComputer>,
    id: String,
    dir: PathBuf,
    to: String,
    mut told: watch::Receiver<()>,
) {
    let Some(program) = homecamd() else {
        return eprintln!("homecamd: the program homecamd isn't next to this one: Wi-Fi cameras need it");
    };
    loop {
        let mut cmd = tokio::process::Command::new(&program);
        cmd.arg("camera");
        cmd.env_remove("COMPUTER_TOKEN")
            .env("COMPUTER_URL", &to)
            .env("CAMERA_NAME", "Wi-Fi camera")
            .env("CAMERA_DIR", &dir)
            .env("WIFI_CAMERA", dir.join(FILE))
            .env("SPEAKER", "off");
        // it ends when its input closes: when it's told to stop, and with this program, however that ends
        cmd.env("END_WITH_PARENT", "1")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .kill_on_drop(true);
        match cmd.spawn() {
            Ok(mut child) => {
                let mut lines = BufReader::new(child.stdout.take().expect("a piped output")).lines();
                loop {
                    tokio::select! {
                        line = lines.next_line() => match line {
                            Ok(Some(l)) => if let Ok(t) = serde_json::from_str::<Option<WifiTrouble>>(&l) { note(&computer, &id, t).await },
                            _ => break,
                        },
                        _ = told.changed() => {
                            drop(child.stdin.take());
                            // it sends what it has left, or is killed as it goes out of view
                            let _ = tokio::time::timeout(Duration::from_secs(5), child.wait()).await;
                            return;
                        }
                    }
                }
                let _ = child.wait().await;
                eprintln!("homecamd: the recorder of Wi-Fi camera {id} ended; starting it again in 5 s");
            }
            Err(e) => eprintln!("homecamd: {}: {e}", program.display()),
        }
        tokio::select! {
            () = tokio::time::sleep(Duration::from_secs(5)) => {}
            _ = told.changed() => return,
        }
    }
}

/// A camera without video counts as offline, whatever its recorder says.
pub(crate) async fn note(computer: &ThisComputer, id: &str, trouble: Option<WifiTrouble>) {
    let was = {
        let mut kept = computer.wifi.kept.lock().expect("wifi lock");
        let Some(k) = kept.get_mut(id) else { return };
        std::mem::replace(&mut k.trouble, trouble)
    };
    if was == trouble {
        return;
    }
    match trouble {
        Some(t) => {
            eprintln!("homecamd: Wi-Fi camera {id} gives no video ({t:?})");
            if was.is_none() {
                let st = computer.store();
                if let Some(c) = st.cameras().get(&computer.home_id, id).ok().flatten() {
                    let _ = st
                        .cameras()
                        .upsert(&computer.home_id, id, &c.name, None, Some(now_ms()));
                }
            }
        }
        None => eprintln!("homecamd: Wi-Fi camera {id} gives video again"),
    }
    computer.health_changed.notify_one();
    computer.announce_cameras().await;
}
