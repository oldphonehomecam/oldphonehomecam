//! homecamd-computer: the home's store on the local network (home): cameras and viewers on the
//! LAN, approval, health, the disk floor, and the link to the server.

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    homecamd::home::cli_main(&args);
}
