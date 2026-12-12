//! Secrets: the owner password (Argon2), the optional second factor (TOTP, RFC 6238), random
//! tokens, and signed proofs of a caller's public address (for site discovery).

use argon2::password_hash::phc::PasswordHash;
use argon2::password_hash::{PasswordHasher, PasswordVerifier};
use argon2::Argon2;
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;

/// 32 random bytes, hex.
pub fn token() -> String {
    hex(&random::<32>())
}

pub fn random<const N: usize>() -> [u8; N] {
    let mut b = [0u8; N];
    getrandom::fill(&mut b).expect("the OS random source works");
    b
}

pub fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// SHA-256 of a token, hex: what is stored instead of the token itself.
pub fn token_hash(token: &str) -> String {
    proto::hash(token.as_bytes())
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
        buf = buf << 8 | x as u32;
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
        buf = buf << 5 | v as u32;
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

fn hmac256(key: &[u8], msg: &str) -> String {
    let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(key).expect("any key length");
    mac.update(msg.as_bytes());
    hex(&mac.finalize().into_bytes())
}

/// A proof that the caller's public address was `ip` at `unix`: `ip|unix|mac`.
pub fn address_proof(key: &[u8], ip: &str, unix: u64) -> String {
    format!("{ip}|{unix}|{}", hmac256(key, &format!("{ip}|{unix}")))
}

/// The address in a proof made in the last 10 minutes with `key`.
pub fn check_address_proof(key: &[u8], proof: &str, now: u64) -> Option<String> {
    let mut f = proof.rsplitn(3, '|');
    let (mac, t, ip) = (f.next()?, f.next()?, f.next()?);
    let t: u64 = t.parse().ok()?;
    (now.saturating_sub(t) <= 600 && t <= now + 60 && hmac256(key, &format!("{ip}|{t}")) == mac).then(|| ip.to_string())
}

/// Do two public addresses belong to the same home? Same IPv4 address, or the same IPv6 /56.
pub fn same_home(a: &str, b: &str) -> bool {
    use std::net::IpAddr;
    match (a.parse::<IpAddr>(), b.parse::<IpAddr>()) {
        (Ok(IpAddr::V4(x)), Ok(IpAddr::V4(y))) => x == y,
        (Ok(IpAddr::V6(x)), Ok(IpAddr::V6(y))) => x.octets()[..7] == y.octets()[..7],
        _ => false,
    }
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
        assert_eq!(totp(&secret, 59), Some(287082));
        assert_eq!(totp(&secret, 1111111109), Some(81804));
        assert!(verify_totp(&secret, "081804", 1111111109 + 25));
        assert!(!verify_totp(&secret, "081805", 1111111109));
    }

    #[test]
    fn address_proofs() {
        let k = random::<32>();
        let p = address_proof(&k, "2804:14c::1", 1000);
        assert_eq!(check_address_proof(&k, &p, 1300), Some("2804:14c::1".into()));
        assert_eq!(check_address_proof(&k, &p, 2000), None, "expired");
        assert_eq!(check_address_proof(&random::<32>(), &p, 1300), None, "other key");
        assert_eq!(check_address_proof(&k, &p.replace("::1", "::2"), 1300), None, "edited");
        assert!(same_home("189.1.2.3", "189.1.2.3") && !same_home("189.1.2.3", "189.1.2.4"));
        assert!(same_home("2804:14c:65:aa00::1", "2804:14c:65:aaff::9") && !same_home("2804:14c:65:aa00::1", "2804:14c:66:aa00::1"));
    }
}

fn unhex(s: &str) -> Option<Vec<u8>> {
    if !s.len().is_multiple_of(2) {
        return None;
    }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(s.get(i..i + 2)?, 16).ok()).collect()
}

/// A browser camera's id for its public key (hex, raw P-256 point).
pub fn camera_id(key_hex: &str) -> String {
    format!("k-{}", &proto::hash(&unhex(key_hex).unwrap_or_default())[..24])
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

    pub fn record(&self, ip: std::net::IpAddr, ok: bool) {
        let mut t = self.tries.lock().expect("limiter lock");
        if ok {
            t.remove(&ip);
        } else {
            let e = t.entry(ip).or_insert((0, std::time::Instant::now()));
            *e = (e.0 + 1, std::time::Instant::now());
        }
        if t.len() > 10_000 {
            t.retain(|_, (_, last)| last.elapsed().as_secs() < 3600);
        }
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
