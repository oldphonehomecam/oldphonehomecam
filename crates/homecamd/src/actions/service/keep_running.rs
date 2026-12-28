//! Starts the home's programs, and starts again one that ended.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

use crate::adapters::files::program_logs::log;
use crate::config::service::settings::settings;

pub(crate) const PROGRAMS: [&str; 2] = ["computer", "recaps"];

pub(crate) struct Kept {
    pub(crate) name: &'static str,
    pub(crate) child: Option<Child>,
    pub(crate) next: Instant,
}

pub(crate) fn start(
    programs: &Path,
    name: &str,
    env: &BTreeMap<String, String>,
    logs: &Path,
) -> std::io::Result<Child> {
    let out = log(logs, name)?;
    let mut cmd = Command::new(programs.join(format!("homecamd{}", std::env::consts::EXE_SUFFIX)));
    cmd.arg(name);
    // what comes with the programs, unless the settings say otherwise
    let web = programs.join("web");
    if web.is_dir() {
        cmd.env("WEB_DIR", web);
    }
    let bundled_ffmpeg = programs.join(format!("ffmpeg{}", std::env::consts::EXE_SUFFIX));
    if bundled_ffmpeg.exists() {
        cmd.env("FFMPEG", bundled_ffmpeg);
    }
    cmd.envs(env)
        .env("END_WITH_PARENT", "1")
        .stdin(Stdio::piped())
        .stdout(out.try_clone()?)
        .stderr(out);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // no black window for it, nor for what it starts
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd.spawn()
}

/// Keep them running until `stop` says so, or its sender is gone. `programs`: their folder; `file`: the
/// settings, read again at each start; `logs`: where what they say goes.
pub fn keep(programs: &Path, file: &Path, logs: &Path, stop: &Receiver<()>) -> Result<(), String> {
    std::fs::create_dir_all(logs).map_err(|e| format!("{}: {e}", logs.display()))?;
    let read = || {
        std::fs::read_to_string(file)
            .map(|t| settings(&t))
            .map_err(|e| format!("{}: {e}", file.display()))
    };
    if read()?.get("KEEP_AWAKE").is_none_or(|v| v != "no") {
        platform::keep_awake();
    }
    let mut all = PROGRAMS.map(|name| Kept {
        name,
        child: None,
        next: Instant::now(),
    });
    loop {
        for k in &mut all {
            if k.child.as_mut().is_some_and(|c| matches!(c.try_wait(), Ok(None))) || Instant::now() < k.next {
                continue;
            }
            // one that fails at once is not started all the time
            k.next = Instant::now() + Duration::from_secs(5);
            k.child = read()
                .and_then(|env| start(programs, k.name, &env, logs).map_err(|e| e.to_string()))
                .inspect_err(|e| eprintln!("homecamd service: {}: {e}", k.name))
                .ok();
        }
        match stop.recv_timeout(Duration::from_secs(1)) {
            Err(RecvTimeoutError::Timeout) => {}
            _ => break,
        }
    }
    // each ends once its input closes
    for k in &mut all {
        if let Some(c) = &mut k.child {
            drop(c.stdin.take());
        }
    }
    let until = Instant::now() + Duration::from_secs(8);
    for c in all.iter_mut().filter_map(|k| k.child.as_mut()) {
        while matches!(c.try_wait(), Ok(None)) && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(100));
        }
        let _ = c.kill();
        let _ = c.wait();
    }
    Ok(())
}
