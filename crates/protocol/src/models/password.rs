//! How long an owner's password is, the same everywhere one is chosen.

pub const MIN_PASSWORD: usize = 10;
/// a password is hashed whole: a very long one would only keep the server busy
pub const MAX_PASSWORD: usize = 256;

pub fn password_fits(password: &str) -> bool {
    (MIN_PASSWORD..=MAX_PASSWORD).contains(&password.chars().count())
}
