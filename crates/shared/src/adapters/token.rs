//! Random bytes and tokens, and what is kept of a token.

use domain::hex;

/// 32 random bytes, hex.
pub fn token() -> String {
    hex(&random::<32>())
}

pub fn random<const N: usize>() -> [u8; N] {
    let mut b = [0u8; N];
    getrandom::fill(&mut b).expect("the OS random source works");
    b
}

/// SHA-256 of a token, hex: what is stored instead of the token itself.
pub fn token_hash(token: &str) -> String {
    domain::hash(token.as_bytes())
}
