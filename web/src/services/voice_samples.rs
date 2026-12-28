//! The samples of a voice, and of a sound to try a speaker with.

use protocol::voice::RATE;

/// Three rising notes, to try a camera's speaker.
pub fn chime() -> Vec<i16> {
    let note = RATE as usize / 4;
    let one = |hz: f32| {
        (0..note).map(move |i| {
            let t = i as f32 / RATE as f32;
            // in quickly, out slowly: no clicks
            let level = (t / 0.01).min(1.0) * (1.0 - i as f32 / note as f32);
            ((t * hz * std::f32::consts::TAU).sin() * level * 24_000.0) as i16
        })
    };
    [523.3, 659.3, 784.0].into_iter().flat_map(one).collect()
}
