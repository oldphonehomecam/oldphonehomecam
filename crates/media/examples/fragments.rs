//! Lists the init segment and fragments of a fragmented MP4: `cargo run --example fragments FILE`
fn main() {
    let path = std::env::args().nth(1).expect("usage: fragments FILE");
    let bytes = std::fs::read(&path).expect("readable file");
    match media::split(&bytes) {
        Ok(s) => {
            let codec = s.track.as_ref().map_or_else(
                || "?".into(),
                |t| format!("{} {}x{}", t.codec_string(), t.width, t.height),
            );
            println!("init {} bytes, {codec}, {} fragments", s.init.len(), s.fragments.len());
            for f in &s.fragments {
                println!(
                    "{:>10.3}s +{:.3}s {:>4} samples {:>8} bytes{}",
                    f.start as f64 / 1e6,
                    f.duration as f64 / 1e6,
                    f.samples,
                    f.bytes.len(),
                    if f.key { " key" } else { "" }
                );
            }
        }
        Err(e) => println!("not a fragmented MP4: {e}"),
    }
}
