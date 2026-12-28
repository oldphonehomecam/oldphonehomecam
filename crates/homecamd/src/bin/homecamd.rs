//! Multi-call `homecamd` binary: runs any built-in role (`computer`, `camera`, `recaps`, `tray`, or
//! `service run`) from one executable, either by subcommand (`homecamd computer`) or by symlink /
//! executable name (`homecamd-computer`).

use std::path::Path;

use homecamd::common::cli::die;

const USAGE: &str = "usage:
  homecamd <computer|camera|recaps|tray|service> [args...]
  homecamd --version

Built-in roles:
  computer    the home's store, approvals, web page, and server link
  camera   a local webcam, Raspberry Pi camera, or Wi-Fi RTSP camera
  recaps   day recaps (daemon or `recaps once`)
  tray     desktop bar status icon (Linux desktop)
  service  run computer + recaps without systemd (`service run [folder]`)";

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let bin = args.first().and_then(|s| Path::new(s).file_stem()).and_then(|s| s.to_str()).unwrap_or("homecamd");
    let (role, rest): (&str, &[String]) = match bin {
        "homecamd-computer" => ("computer", &args[1..]),
        "homecamd-camera" => ("camera", &args[1..]),
        "homecamd-recaps" => ("recaps", &args[1..]),
        "homecamd-tray" => ("tray", &args[1..]),
        "homecamd-service" => ("service", &args[1..]),
        _ => match args.get(1).map(String::as_str) {
            Some("-V" | "--version") => {
                println!("homecamd {}", env!("CARGO_PKG_VERSION"));
                return;
            }
            Some("-h" | "--help") => {
                println!("{USAGE}");
                return;
            }
            Some(r) => (r, &args[2..]),
            None => die(USAGE),
        },
    };
    match role {
        "computer" => homecamd::home::cli_main(rest),
        "camera" => homecamd::camera::cli_main(rest),
        "recaps" => homecamd::recaps::cli_main(rest),
        "tray" => tray_main(rest),
        "service" => service_run(rest),
        _ => die(USAGE),
    }
}

#[cfg(target_os = "linux")]
fn tray_main(args: &[String]) {
    homecamd::tray::cli_main(args);
}

#[cfg(not(target_os = "linux"))]
fn tray_main(_args: &[String]) {
    die("tray is only available on a Linux desktop");
}

fn service_run(args: &[String]) {
    match args.first().map(String::as_str) {
        Some("run") if args.len() <= 2 => {
            let dir = args.get(1).map_or_else(homecamd::service::folder, std::path::PathBuf::from);
            let me = std::env::current_exe().unwrap_or_else(|e| die(&e.to_string()));
            let programs = me.parent().map_or_else(std::path::PathBuf::new, Path::to_path_buf);
            let (tell, told) = std::sync::mpsc::channel();
            platform::end_with_parent(move || drop(tell));
            homecamd::service::keep(&programs, &dir.join("homecam.env"), &dir.join("logs"), &told).unwrap_or_else(|e| die(&e));
        }
        _ => die("usage: homecamd service run [folder]"),
    }
}
