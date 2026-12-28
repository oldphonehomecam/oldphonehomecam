//! homecamd-recaps: the day recaps (recaps), its own low-priority process next to the home computer,
//! sharing the home's store: a picture and a 10 s video per camera and finished day.

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    homecamd::recaps::cli_main(&args);
}
