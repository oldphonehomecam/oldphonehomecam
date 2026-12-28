//! A name for a passkey made here.

use crate::locales::{fill, w};

/// A short name for a passkey made here, from the browser: "Chrome on Android".
pub(crate) fn device_name(ua: &str) -> String {
    // the order matters: Edge and Opera say "Chrome" too, and Chrome says "Safari"
    let browser = [
        ("Edg", "Edge"),
        ("OPR/", "Opera"),
        ("SamsungBrowser/", "Samsung Internet"),
        ("Firefox/", "Firefox"),
        ("FxiOS/", "Firefox"),
        ("CriOS/", "Chrome"),
        ("Chrome/", "Chrome"),
        ("Safari/", "Safari"),
    ]
    .into_iter()
    .find_map(|(mark, name)| ua.contains(mark).then_some(name));
    // and Android says "Linux"
    let system = [
        ("Android", "Android"),
        ("iPhone", "iPhone"),
        ("iPad", "iPad"),
        ("Windows", "Windows"),
        ("Macintosh", "Mac"),
        ("CrOS", "ChromeOS"),
        ("Linux", "Linux"),
    ]
    .into_iter()
    .find_map(|(mark, name)| ua.contains(mark).then_some(name));
    match (browser, system) {
        (Some(b), Some(s)) => fill(w().auth.passkey_device_name, &[("browser", &b), ("system", &s)]),
        (Some(one), None) | (None, Some(one)) => one.into(),
        (None, None) => w().auth.passkey_default_name.into(),
    }
}
