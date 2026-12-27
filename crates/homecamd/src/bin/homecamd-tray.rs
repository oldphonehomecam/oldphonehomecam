//! homecamd-tray: the sign on the home computer's bar (tray): red while this computer's webcam
//! records, with "Stop camera" one click away; the home's state and page.

#[cfg(target_os = "linux")]
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    homecamd::tray::cli_main(&args);
}

#[cfg(not(target_os = "linux"))]
fn main() {
    homecamd::common::cli::die("only on a Linux desktop");
}
