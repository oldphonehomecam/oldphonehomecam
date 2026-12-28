//! What the owner says to a camera: up to [`MAX_S`] seconds of one channel at [`RATE`], in 8 bits
//! a sample (G.711 µ-law, which keeps a voice clear at half the size), as base64 inside a message.

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;

/// samples a second
pub const RATE: u32 = 16_000;
/// the longest message, seconds
pub const MAX_S: u32 = 30;
/// how loud a camera plays it unless the owner chose otherwise, percent
pub const VOLUME: u8 = 70;

/// What a camera answers to a message that comes while another one plays.
pub const BUSY: &str = "it's still playing the last message";

const BIAS: i32 = 0x84;

const fn squeeze(s: i16) -> u8 {
    let sign = if s < 0 { 0x80 } else { 0 };
    let mut m = (s as i32).abs();
    if m > 32_635 {
        m = 32_635;
    }
    m += BIAS;
    // the place of the highest bit, from bit 7 up
    let exp = 24 - (m as u32).leading_zeros() as i32;
    !(sign | (exp << 4) as u8 | ((m >> (exp + 3)) & 0x0f) as u8)
}

const fn widen(b: u8) -> i16 {
    let b = !b;
    let m = ((((b & 0x0f) as i32) << 3) + BIAS) << ((b >> 4) & 7);
    (if b & 0x80 == 0 { m - BIAS } else { BIAS - m }) as i16
}

pub fn encode(pcm: &[i16]) -> String {
    STANDARD.encode(pcm.iter().map(|&s| squeeze(s)).collect::<Vec<u8>>())
}

/// Its samples; none if it isn't a voice message, or is empty or too long.
pub fn decode(sound: &str) -> Option<Vec<i16>> {
    let max = (RATE * MAX_S) as usize;
    // before making room for it
    if sound.is_empty() || sound.len() > max.div_ceil(3) * 4 {
        return None;
    }
    let bytes = STANDARD.decode(sound).ok().filter(|b| b.len() <= max)?;
    Some(bytes.into_iter().map(widen).collect())
}

/// Samples at `percent` of their loudness, for a camera that can't turn its speaker up or down.
pub fn at_volume(pcm: &[i16], percent: u8) -> Vec<i16> {
    pcm.iter()
        .map(|&s| (i32::from(s) * i32::from(percent.min(100)) / 100) as i16)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_voice_survives_within_its_steps() {
        for s in (i16::MIN..=i16::MAX).step_by(7) {
            let back = i32::from(widen(squeeze(s)));
            let off = (back - i32::from(s)).abs();
            assert!(off <= (i32::from(s).abs() / 16).max(8) + 132, "{s} became {back}");
            assert!(s == 0 || back == 0 || (back > 0) == (s > 0));
        }
        assert_eq!(widen(squeeze(0)), 0);
    }

    #[test]
    fn only_messages_that_fit() {
        let full = vec![1000i16; (RATE * MAX_S) as usize];
        assert_eq!(decode(&encode(&full)).map(|v| v.len()), Some(full.len()));
        assert!(decode(&encode(&[&full[..], &[0]].concat())).is_none());
        assert!(decode("").is_none() && decode("not base64!").is_none());
        assert_eq!(at_volume(&[1000, -1000], 50), [500, -500]);
    }
}
