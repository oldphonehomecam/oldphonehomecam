//! Formatting and checking of link codes, 6-digit codes, authenticator keys and return addresses.

/// Normalize a link code into uppercase `XXXX-XXXX` (at most 8 letters/digits).
pub(crate) fn format_link_code(raw: &str) -> String {
    let clean: String = raw
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .take(8)
        .map(|c| c.to_ascii_uppercase())
        .collect();
    if clean.len() > 4 {
        format!("{}-{}", &clean[..4], &clean[4..])
    } else {
        clean
    }
}

/// How many letters and digits are in a link code input.
pub(crate) fn link_code_len(raw: &str) -> usize {
    raw.chars().filter(char::is_ascii_alphanumeric).count()
}

/// Group a base32 authenticator key in 4-character blocks for easy reading.
pub(crate) fn group_secret(secret: &str) -> String {
    let clean: Vec<char> = secret.chars().filter(|c| !c.is_whitespace()).collect();
    let mut out = String::with_capacity(clean.len() + clean.len() / 4);
    for (i, ch) in clean.into_iter().enumerate() {
        if i > 0 && i % 4 == 0 {
            out.push(' ');
        }
        out.push(ch);
    }
    out
}

/// Keep only ASCII digits from a 6-digit authenticator code input.
pub(crate) fn totp_digits(raw: &str) -> String {
    raw.chars().filter(char::is_ascii_digit).collect()
}

/// Keep a return address only when it is an http(s) URL, stripped of any `#…` fragment.
pub(crate) fn safe_return_url(url: &str) -> Option<&str> {
    let base = url.split('#').next()?.trim();
    (base.starts_with("http://") || base.starts_with("https://")).then_some(base)
}
