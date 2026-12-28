//! Print what the detector sees in a raw gray file (320x184 frames at `fps`), 2 frames a second.
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let g = std::fs::read(&a[0]).unwrap();
    let fps: usize = a[1].parse().unwrap();
    let p = detect::Params::default();
    let mut d = detect::Detector::new(&p);
    let n = detect::W * detect::H;
    for (i, f) in g.chunks_exact(n).enumerate().step_by(fps / 2) {
        let r = d.push(f);
        if r.active || r.moving {
            println!(
                "t={:.1} active={} moving={} blocks={}",
                i as f64 / fps as f64,
                r.active,
                r.moving,
                r.blocks
            );
        }
    }
}
