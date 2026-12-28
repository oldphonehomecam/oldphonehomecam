//! Secrets: the owner password (Argon2), the optional second factor (TOTP, RFC 6238), random
//! tokens, and the cameras' key proofs.

use argon2::password_hash::phc::PasswordHash;
use argon2::password_hash::{PasswordHasher, PasswordVerifier};
use argon2::Argon2;
use hmac::{Hmac, KeyInit, Mac};

/// 32 random bytes, hex.
pub fn token() -> String {
    hex(&random::<32>())
}

pub fn random<const N: usize>() -> [u8; N] {
    let mut b = [0u8; N];
    getrandom::fill(&mut b).expect("the OS random source works");
    b
}

pub use domain::hex;

/// SHA-256 of a token, hex: what is stored instead of the token itself.
pub fn token_hash(token: &str) -> String {
    domain::hash(token.as_bytes())
}

/// The PHC string for a password (Argon2id, default parameters).
pub fn hash_password(password: &str) -> String {
    Argon2::default().hash_password_with_salt(password.as_bytes(), &random::<16>()).expect("argon2 hashes").to_string()
}

pub fn verify_password(phc: &str, password: &str) -> bool {
    PasswordHash::new(phc).is_ok_and(|h| Argon2::default().verify_password(password.as_bytes(), &h).is_ok())
}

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

fn unbase32(s: &str) -> Option<Vec<u8>> {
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

/// Accepts the code of the current step or one step either side (clock drift).
pub fn verify_totp(secret: &str, code: &str, unix: u64) -> bool {
    let Ok(code) = code.trim().parse::<u32>() else { return false };
    [unix.saturating_sub(30), unix, unix + 30].iter().any(|&t| totp(secret, t) == Some(code))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passwords() {
        let h = hash_password("correct horse");
        assert!(h.starts_with("$argon2id$"));
        assert!(verify_password(&h, "correct horse"));
        assert!(!verify_password(&h, "wrong"));
        assert!(!verify_password("garbage", "correct horse"));
    }

    #[test]
    fn totp_matches_rfc6238() {
        // RFC 6238 appendix B, SHA-1 secret "12345678901234567890"
        let secret = base32(b"12345678901234567890");
        assert_eq!(totp(&secret, 59), Some(287_082));
        assert_eq!(totp(&secret, 1_111_111_109), Some(81804));
        assert!(verify_totp(&secret, "081804", 1_111_111_109 + 25));
        assert!(!verify_totp(&secret, "081805", 1_111_111_109));
    }
}

use domain::unhex;

/// A browser camera's id for its public key (hex, raw P-256 point).
pub fn camera_id(key_hex: &str) -> String {
    format!("k-{}", &domain::hash(&unhex(key_hex).unwrap_or_default())[..24])
}

/// Did the holder of `key_hex` sign this challenge?
pub fn camera_proof_ok(key_hex: &str, nonce: &str, sig_hex: &str) -> bool {
    use ring::signature::{UnparsedPublicKey, ECDSA_P256_SHA256_FIXED};
    let (Some(key), Some(sig)) = (unhex(key_hex), unhex(sig_hex)) else { return false };
    UnparsedPublicKey::new(&ECDSA_P256_SHA256_FIXED, key).verify(format!("homecam-camera:{nonce}").as_bytes(), &sig).is_ok()
}

/// Slows down password guessing: after 5 wrong tries from one address, each further try waits
/// twice as long as the last (up to 15 minutes); a right password clears the count.
#[derive(Default)]
pub struct Limiter {
    tries: std::sync::Mutex<std::collections::HashMap<std::net::IpAddr, (u32, std::time::Instant)>>,
}

impl Limiter {
    /// Seconds this address must still wait before trying again (0: go ahead).
    pub fn wait_s(&self, ip: std::net::IpAddr) -> u64 {
        let t = self.tries.lock().expect("limiter lock");
        match t.get(&ip) {
            Some(&(n, last)) if n >= 5 => {
                let backoff = (1u64 << (n - 5).min(10)).min(900);
                backoff.saturating_sub(last.elapsed().as_secs())
            }
            _ => 0,
        }
    }

    /// Wrong tries this address has before waits start.
    pub fn left(&self, ip: std::net::IpAddr) -> u32 {
        5u32.saturating_sub(self.tries.lock().expect("limiter lock").get(&ip).map_or(0, |t| t.0))
    }

    pub fn record(&self, ip: std::net::IpAddr, ok: bool) {
        let mut t = self.tries.lock().expect("limiter lock");
        if ok {
            t.remove(&ip);
        } else {
            let e = t.entry(ip).or_insert_with(|| (0, std::time::Instant::now()));
            *e = (e.0 + 1, std::time::Instant::now());
        }
        if t.len() > 10_000 {
            t.retain(|_, (_, last)| last.elapsed().as_secs() < 3600);
        }
    }
}

#[cfg(test)]
mod limiter_tests {
    use super::Limiter;

    #[test]
    fn tries_left_then_wait() {
        let l = Limiter::default();
        let ip = std::net::IpAddr::from([10, 0, 0, 1]);
        assert_eq!((l.left(ip), l.wait_s(ip)), (5, 0));
        for left in (0..5).rev() {
            l.record(ip, false);
            assert_eq!(l.left(ip), left);
        }
        assert_eq!(l.wait_s(ip), 1, "the first wait after 5 wrong tries");
        l.record(ip, true);
        assert_eq!((l.left(ip), l.wait_s(ip)), (5, 0), "a right login clears the count");
    }
}

#[cfg(test)]
mod camera_tests {
    use super::*;
    use ring::signature::{EcdsaKeyPair, KeyPair, ECDSA_P256_SHA256_FIXED_SIGNING};

    #[test]
    fn camera_proofs() {
        let rng = ring::rand::SystemRandom::new();
        let pkcs8 = EcdsaKeyPair::generate_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, &rng).unwrap();
        let kp = EcdsaKeyPair::from_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, pkcs8.as_ref(), &rng).unwrap();
        let key = hex(kp.public_key().as_ref());
        let sig = hex(kp.sign(&rng, b"homecam-camera:abc").unwrap().as_ref());
        assert!(camera_proof_ok(&key, "abc", &sig));
        assert!(!camera_proof_ok(&key, "abd", &sig));
        assert!(camera_id(&key).starts_with("k-") && camera_id(&key).len() == 26);
    }

    #[test]
    fn limiter_backs_off() {
        let l = Limiter::default();
        let ip = "10.0.0.1".parse().unwrap();
        for _ in 0..5 {
            assert_eq!(l.wait_s(ip), 0);
            l.record(ip, false);
        }
        assert!(l.wait_s(ip) > 0);
        l.record(ip, true);
        assert_eq!(l.wait_s(ip), 0);
    }
}
