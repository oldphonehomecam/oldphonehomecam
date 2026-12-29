//! Signed login statements from the cloud to a linked home computer (`docs/SIGN-IN.md` step 3).

use ring::signature::{UnparsedPublicKey, ED25519};

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct AccountStatement {
    pub iss: String,
    pub aud: String,
    pub sub: String,
    pub role: String,
    pub nonce: String,
    pub exp: u64,
}

impl AccountStatement {
    pub fn to_json_bytes(&self) -> Vec<u8> {
        serde_json::json!({
            "iss": self.iss,
            "aud": self.aud,
            "sub": self.sub,
            "role": self.role,
            "nonce": self.nonce,
            "exp": self.exp,
        })
        .to_string()
        .into_bytes()
    }

    pub fn from_json_bytes(bytes: &[u8]) -> Option<Self> {
        let v: serde_json::Value = serde_json::from_slice(bytes).ok()?;
        let s = |k: &str| v.get(k)?.as_str().map(str::to_string);
        Some(Self {
            iss: s("iss")?,
            aud: s("aud")?,
            sub: s("sub")?,
            role: s("role")?,
            nonce: s("nonce")?,
            exp: v.get("exp")?.as_u64()?,
        })
    }
}

fn unhex(s: &str) -> Option<Vec<u8>> {
    let (chunks, rem) = s.as_bytes().as_chunks::<2>();
    if !rem.is_empty() {
        return None;
    }
    let mut out = Vec::with_capacity(chunks.len());
    for pair in chunks {
        let hi = (pair[0] as char).to_digit(16)?;
        let lo = (pair[1] as char).to_digit(16)?;
        out.push(((hi << 4) | lo) as u8);
    }
    Some(out)
}

/// Verify an Ed25519-signed [`AccountStatement`] for `expected_home` and `expected_nonce` at `now`.
pub fn verify_statement(
    pubkey_hex: &str,
    payload_hex: &str,
    sig_hex: &str,
    expected_home: &str,
    expected_nonce: &str,
    now: u64,
) -> Option<AccountStatement> {
    let pk = unhex(pubkey_hex.trim())?;
    let payload = unhex(payload_hex.trim())?;
    let sig = unhex(sig_hex.trim())?;
    if pk.len() != 32 || sig.len() != 64 {
        return None;
    }
    UnparsedPublicKey::new(&ED25519, &pk).verify(&payload, &sig).ok()?;
    let stmt = AccountStatement::from_json_bytes(&payload)?;
    if stmt.aud != expected_home || stmt.nonce != expected_nonce || stmt.role != "owner" || stmt.exp <= now {
        return None;
    }
    Some(stmt)
}
