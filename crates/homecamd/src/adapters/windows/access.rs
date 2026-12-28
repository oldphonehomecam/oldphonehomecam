//! Who gets to the home on Windows: its folders, and its page through the firewall.

use std::ffi::{OsStr, OsString};
use std::path::Path;
use std::process::Command;

use crate::adapters::programs::folder_of_programs;
use crate::adapters::windows::services::TITLE;

fn run(program: &str, args: &[&OsStr]) -> Result<(), String> {
    let out = Command::new(program)
        .args(args)
        .output()
        .map_err(|e| format!("{program}: {e}"))?;
    if out.status.success() {
        return Ok(());
    }
    Err(format!(
        "{program}: {} {}",
        String::from_utf8_lossy(&out.stdout).trim(),
        String::from_utf8_lossy(&out.stderr).trim()
    ))
}

/// Only Windows, its administrators and the account the home runs as (by their fixed ids: the names
/// are translated). A folder's files take that from it.
pub(crate) fn only_the_home(dir: &Path) -> Result<(), String> {
    let grant = ["*S-1-5-18:(OI)(CI)F", "*S-1-5-32-544:(OI)(CI)F", "*S-1-5-19:(OI)(CI)F"].map(OsStr::new);
    let mut args = vec![dir.as_os_str(), OsStr::new("/inheritance:r"), OsStr::new("/grant:r")];
    args.extend(grant);
    run("icacls", &args)
}

/// Phones reach the page from this network, and from nowhere else.
pub(crate) fn way_in(open: bool) -> Result<(), String> {
    let name = format!("name={TITLE}");
    let rule = ["advfirewall", "firewall"].map(OsStr::new);
    // none yet is fine
    let _ = run(
        "netsh",
        &[&rule[..], &["delete", "rule", &name].map(OsStr::new)].concat(),
    );
    if !open {
        return Ok(());
    }
    let mut program = OsString::from("program=");
    program.push(folder_of_programs().join("homecamd.exe"));
    let mut args = [
        &rule[..],
        &[
            "add",
            "rule",
            &name,
            "dir=in",
            "action=allow",
            "profile=any",
            "remoteip=localsubnet",
        ]
        .map(OsStr::new),
    ]
    .concat();
    args.push(&program);
    run("netsh", &args)
}
