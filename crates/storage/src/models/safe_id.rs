//! Ids that may become folder names.

/// Home and camera ids become folder names: keep them to a safe alphabet.
pub fn safe_id(s: &str) -> bool {
    !s.is_empty() && s.len() <= 64 && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}
