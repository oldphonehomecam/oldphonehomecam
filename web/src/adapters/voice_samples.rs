//! The samples of a recorded voice.

use protocol::voice::{MAX_S, RATE};

/// Old phones are quiet: a soft voice is raised, up to four times (more would raise the noise).
pub(crate) fn samples(wave: &[f32]) -> Vec<i16> {
    let peak = wave.iter().fold(0f32, |m, s| m.max(s.abs()));
    let gain = (0.9 / peak.max(0.001)).min(4.0) * 32_767.0;
    wave.iter()
        .take((RATE * MAX_S) as usize)
        .map(|s| (s * gain) as i16)
        .collect()
}
