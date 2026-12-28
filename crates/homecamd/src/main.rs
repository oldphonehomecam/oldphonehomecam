//! homecamd: every program of a home but the one that recognises, in one. The first word says which one
//! runs: the home computer, a camera, the day recaps, the sign on the bar, or the service that keeps them
//! running where there is no systemd.

use homecamd::actions::{camera, home, recaps, service};
use shared::command_line::die;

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
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some((role, rest)) = args.split_first() else {
        die(USAGE)
    };
    match role.as_str() {
        "-V" | "--version" => println!("homecamd {}", env!("CARGO_PKG_VERSION")),
        "-h" | "--help" => println!("{USAGE}"),
        "computer" => home::command::cli_main(rest),
        "camera" => camera::command::cli_main(rest),
        "recaps" => recaps::command::cli_main(rest),
        "tray" => tray(rest),
        "service" => service::command::cli_main(rest),
        _ => die(USAGE),
    }
}

#[cfg(target_os = "linux")]
fn tray(args: &[String]) {
    homecamd::actions::tray::command::cli_main(args);
}

#[cfg(not(target_os = "linux"))]
fn tray(_args: &[String]) {
    die("tray is only available on a Linux desktop");
}
