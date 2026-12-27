//! homecamd-camera: a webcam on this Linux machine as a homecam camera.

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    homecamd::camera::cli_main(&args);
}
