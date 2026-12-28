//! Keeping the home's programs running where there's no systemd (`homecamd-service`, on Windows): it
//! reads the home's settings, starts the home computer and the recaps next to it, starts again one that ended,
//! and writes what they say to files.

use std::collections::BTreeMap;
use std::fs::{File, OpenOptions};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

const PROGRAMS: [&str; 2] = ["computer", "recaps"];
/// a log starts over past this, keeping the last one
const LOG_MOST: u64 = 5 << 20;

/// The settings file: `KEY=value` lines, as `install.sh` writes them too.
pub fn settings(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| l.split_once('='))
        .map(|(k, v)| (k.trim().to_string(), v.strip_prefix('"').and_then(|v| v.strip_suffix('"')).unwrap_or(v).to_string()))
        .collect()
}

/// A new home's settings, with its video in `store`.
pub fn new_settings(store: &Path) -> String {
    format!(
        "# This home's settings, written by the installer. Restart the service \"Old Phone Home Cam\" to use a change.\r\n\
         HOME_ID=home-{}\r\n\
         # where the video is kept\r\n\
         STORE_DIR=\"{}\"\r\n\
         # the home's page on the Wi-Fi: plain HTTP to watch, HTTPS for cameras too\r\n\
         HTTP_ADDR=0.0.0.0:8766\r\n\
         HTTPS_ADDR=0.0.0.0:8767\r\n\
         # a name and a real certificate for that HTTPS page, so browsers don't warn (empty: none)\r\n\
         NAMES_SERVER=https://api.oldphonehomecam.com\r\n\
         # \"no\" lets this computer go to sleep by itself, and the home with it\r\n\
         KEEP_AWAKE=yes\r\n",
        &crate::common::auth::token()[..8],
        store.display()
    )
}

struct Kept {
    name: &'static str,
    child: Option<Child>,
    next: Instant,
}

fn log(dir: &Path, name: &str) -> std::io::Result<File> {
    let file = dir.join(format!("{name}.log"));
    if std::fs::metadata(&file).is_ok_and(|m| m.len() > LOG_MOST) {
        let _ = std::fs::rename(&file, dir.join(format!("{name}.old.log")));
    }
    OpenOptions::new().create(true).append(true).open(file)
}

fn start(programs: &Path, name: &str, env: &BTreeMap<String, String>, logs: &Path) -> std::io::Result<Child> {
    let out = log(logs, name)?;
    let bin = programs.join(format!("homecamd-{name}{}", std::env::consts::EXE_SUFFIX));
    let mut cmd = if bin.exists() {
        Command::new(bin)
    } else {
        let mut c = Command::new(programs.join(format!("homecamd{}", std::env::consts::EXE_SUFFIX)));
        c.arg(name);
        c
    };
    // what comes with the programs, unless the settings say otherwise
    let web = programs.join("web");
    if web.is_dir() {
        cmd.env("WEB_DIR", web);
    }
    let bundled_ffmpeg = programs.join(format!("ffmpeg{}", std::env::consts::EXE_SUFFIX));
    if bundled_ffmpeg.exists() {
        cmd.env("FFMPEG", bundled_ffmpeg);
    }
    cmd.envs(env).env("END_WITH_PARENT", "1").stdin(Stdio::piped()).stdout(out.try_clone()?).stderr(out);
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
    let read = || std::fs::read_to_string(file).map(|t| settings(&t)).map_err(|e| format!("{}: {e}", file.display()));
    if read()?.get("KEEP_AWAKE").is_none_or(|v| v != "no") {
        platform::keep_awake();
    }
    let mut all = PROGRAMS.map(|name| Kept { name, child: None, next: Instant::now() });
    loop {
        for k in &mut all {
            if k.child.as_mut().is_some_and(|c| matches!(c.try_wait(), Ok(None))) || Instant::now() < k.next {
                continue;
            }
            // one that fails at once is not started all the time
            k.next = Instant::now() + Duration::from_secs(5);
            k.child = read().and_then(|env| start(programs, k.name, &env, logs).map_err(|e| e.to_string())).inspect_err(|e| eprintln!("homecamd-service: {}: {e}", k.name)).ok();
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

/// Where the home's settings and logs are on Windows: the same folder for every user of the computer.
pub fn folder() -> PathBuf {
    PathBuf::from(std::env::var_os("ProgramData").unwrap_or_else(|| r"C:\ProgramData".into())).join("Old Phone Home Cam")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_settings_as_the_installers_write_them() {
        let s = settings("# a comment\nHOME_ID=home-1\r\nSTORE_DIR=\"D:\\My videos\\Old Phone Home Cam\"\n\nNAMES_SERVER=\nX=a=b\n");
        let get = |k: &str| s.get(k).map(String::as_str);
        assert_eq!((get("HOME_ID"), get("STORE_DIR")), (Some("home-1"), Some(r"D:\My videos\Old Phone Home Cam")));
        assert_eq!((get("NAMES_SERVER"), get("X"), s.len()), (Some(""), Some("a=b"), 4));
    }

    #[test]
    fn a_new_home_has_its_own_id_and_reads_back() {
        let s = settings(&new_settings(Path::new(r"D:\Old Phone Home Cam")));
        assert_eq!(s["STORE_DIR"], r"D:\Old Phone Home Cam");
        assert!(storage::db::safe_id(&s["HOME_ID"]) && s["HOME_ID"].len() == 13);
        assert_ne!(s["HOME_ID"], settings(&new_settings(Path::new("x")))["HOME_ID"]);
    }

    /// Two scripts stand in for the programs: one ends by itself, both end when told.
    #[cfg(unix)]
    #[test]
    fn starts_again_what_ended_and_stops_all() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("homecam-service-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for (name, what) in [("computer", "echo computer $HOME_ID; cat >/dev/null; echo computer done"), ("recaps", "echo recaps; exit 3")] {
            let f = dir.join(format!("homecamd-{name}"));
            std::fs::write(&f, format!("#!/bin/sh\n{what}\n")).unwrap();
            std::fs::set_permissions(&f, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        std::fs::write(dir.join("env"), "HOME_ID=home-1\n").unwrap();
        let (tell, told) = std::sync::mpsc::channel();
        let d = dir.clone();
        let t = std::thread::spawn(move || keep(&d, &d.join("env"), &d.join("logs"), &told));
        std::thread::sleep(Duration::from_millis(6500));
        drop(tell);
        t.join().unwrap().unwrap();
        let said = |n: &str| std::fs::read_to_string(dir.join(format!("logs/{n}.log"))).unwrap();
        assert_eq!(said("computer"), "computer home-1\ncomputer done\n");
        assert_eq!(said("recaps"), "recaps\nrecaps\n", "started again after 5 s");
        std::fs::remove_dir_all(dir).unwrap();
    }
}
