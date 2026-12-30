//! The optional second factor of a login: TOTP (RFC 6238), its secret in base32.

use hmac::{Hmac, KeyInit, Mac};

/// RFC 4648 base32 (no padding), as used by authenticator apps.
pub fn base32(b: &[u8]) -> String {
    const A: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
    let (mut out, mut buf, mut bits) = (String::new(), 0u32, 0);
    for &x in b {
        buf = buf << 8 | u32::from(x);
        bits += 8;
        while bits >= 5 {
            out.push(A[(buf >> (bits - 5) & 31) as usize] as char);
            bits -= 5;
        }
    }
    if bits > 0 {
        out.push(A[(buf << (5 - bits) & 31) as usize] as char);
    }
    out
}

pub(crate) fn unbase32(s: &str) -> Option<Vec<u8>> {
    let (mut out, mut buf, mut bits) = (vec![], 0u32, 0);
    for c in s.bytes().filter(|c| *c != b'=' && *c != b' ') {
        let v = match c.to_ascii_uppercase() {
            c @ b'A'..=b'Z' => c - b'A',
            c @ b'2'..=b'7' => c - b'2' + 26,
            _ => return None,
        };
        buf = buf << 5 | u32::from(v);
        bits += 5;
        if bits >= 8 {
            out.push((buf >> (bits - 8)) as u8);
            bits -= 8;
        }
    }
    Some(out)
}

/// The 6-digit TOTP code for a base32 secret at `unix` seconds (30 s steps, HMAC-SHA1).
pub fn totp(secret: &str, unix: u64) -> Option<u32> {
    let key = unbase32(secret)?;
    let mut mac = <Hmac<sha1::Sha1> as KeyInit>::new_from_slice(&key).ok()?;
    mac.update(&(unix / 30).to_be_bytes());
    let h = mac.finalize().into_bytes();
    let o = (h[19] & 0xf) as usize;
    let v = u32::from_be_bytes([h[o] & 0x7f, h[o + 1], h[o + 2], h[o + 3]]);
    Some(v % 1_000_000)
}

/// Accepts the code of the current step or one step either side (clock drift), ignoring spaces.
pub fn verify_totp(secret: &str, code: &str, unix: u64) -> bool {
    let digits: String = code.chars().filter(|c| !c.is_whitespace()).collect();
    if digits.len() != 6 || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    let Ok(code) = digits.parse::<u32>() else {
        return false;
    };
    [unix.saturating_sub(30), unix, unix + 30]
        .iter()
        .any(|&t| totp(secret, t) == Some(code))
}
