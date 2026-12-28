//! The login in a question, as a digest, never in the open; made with the camera's own time.

use base64::prelude::{Engine, BASE64_STANDARD};
use domain::WifiLogin;
use sha1::{Digest, Sha1};

use crate::adapters::onvif::xml::{inner, text};
use crate::models::escaping::esc;

pub(crate) struct Login<'a> {
    pub(crate) login: &'a WifiLogin,
    /// how far the camera's clock is ahead of ours, s
    pub(crate) ahead: i64,
}

impl Login<'_> {
    /// WS-Security's digest: the password itself never goes out.
    pub(crate) fn header(&self) -> String {
        if self.login.login_name.is_empty() {
            return String::new();
        }
        let mut nonce = [0u8; 16];
        getrandom::fill(&mut nonce).expect("random bytes");
        let created = jiff::Timestamp::from_second(jiff::Timestamp::now().as_second() + self.ahead)
            .unwrap_or_else(|_| jiff::Timestamp::now())
            .to_string();
        let digest = Sha1::new()
            .chain_update(nonce)
            .chain_update(&created)
            .chain_update(&self.login.password)
            .finalize();
        format!(
            r#"<s:Header><Security s:mustUnderstand="1" xmlns="http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-wssecurity-secext-1.0.xsd"><UsernameToken><Username>{}</Username><Password Type="http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-username-token-profile-1.0#PasswordDigest">{}</Password><Nonce EncodingType="http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-soap-message-security-1.0#Base64Binary">{}</Nonce><Created xmlns="http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-wssecurity-utility-1.0.xsd">{created}</Created></UsernameToken></Security></s:Header>"#,
            esc(&self.login.login_name),
            BASE64_STANDARD.encode(digest),
            BASE64_STANDARD.encode(nonce),
        )
    }
}

/// The camera's own time, UTC seconds.
pub(crate) fn clock(xml: &str) -> Option<i64> {
    let utc = inner(xml, "UTCDateTime").into_iter().next()?;
    let n = |tag: &str| text(utc, tag)?.parse::<i16>().ok();
    let small = |tag: &str| i8::try_from(n(tag)?).ok();
    let t = jiff::civil::DateTime::new(
        n("Year")?,
        small("Month")?,
        small("Day")?,
        small("Hour")?,
        small("Minute")?,
        small("Second")?,
        0,
    )
    .ok()?;
    Some(t.to_zoned(jiff::tz::TimeZone::UTC).ok()?.timestamp().as_second())
}
