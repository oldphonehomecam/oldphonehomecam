//! The start page `/` (docs/design/05-start.md): which home this is, and its two jobs.

use leptos::prelude::*;

use crate::{Found, Sites, use_site, util};

/// Can this page use the camera? Browsers allow it only on HTTPS (and on this machine).
pub fn secure_page() -> bool {
    util::get(&util::window().into(), "isSecureContext").as_bool().unwrap_or(true)
}

/// Where "Use this device as a camera" goes: this address's camera page when it can use the
/// camera, else the home computer's secure address, else nowhere.
pub fn camera_href(f: &Found) -> Option<String> {
    if secure_page() { Some(format!("/camera?site={}", f.id)) } else { f.secure.as_ref().map(|s| format!("{s}/camera?site={}", f.id)) }
}

/// The camera link is the home computer's bare address (self-signed: the browser warns once), not
/// its name (a real certificate).
fn by_address(f: &Found) -> bool {
    let host = f.secure.as_deref().and_then(|u| u.strip_prefix("https://")).and_then(|r| r.split(':').next()).unwrap_or("");
    host.parse::<std::net::Ipv4Addr>().is_ok()
}

pub fn set_title(t: &str) {
    if let Some(d) = util::window().document() {
        d.set_title(t);
    }
}

#[component]
pub fn Start() -> impl IntoView {
    let Sites { found, searched, .. } = use_site();
    let home = move || found.get().into_iter().next();
    Effect::new(move |_| set_title(&home().map_or_else(|| "Old Phone Home Cam".into(), |f| format!("{} · Old Phone Home Cam", f.name))));
    view! {
        <div class="start-page">
            {move || match (home(), searched.get()) {
                (Some(f), _) => at_home(&f).into_any(),
                (None, false) => view! { <h1>"Old Phone Home Cam"</h1><p class="lead">"Looking for your home…"</p> }.into_any(),
                (None, true) => outside().into_any(),
            }}
        </div>
    }
}

/// On the home computer's own address: the home's name and its two jobs.
fn at_home(f: &Found) -> impl IntoView {
    let camera = match camera_href(f) {
        Some(href) => view! {
            <a class="job" href=href>
                <span class="t">"Use this device as a camera"</span>
                <span>"Record what this phone or computer sees, for the home."</span>
                {(!secure_page() && by_address(f)).then(|| view! { <span class="hint">"Opens the home computer's secure address. The browser warns about it once."</span> })}
            </a>
        }
        .into_any(),
        None => view! {
            <div class="job off">
                <span class="t">"Use this device as a camera"</span>
                <span>"Not available on this home yet: cameras need the home computer's secure address. The owner can turn it on."</span>
            </div>
        }
        .into_any(),
    };
    view! {
        <h1>{f.name.clone()}</h1>
        <p class="lead">"You're on this home's Wi-Fi."</p>
        <ul class="jobs">
            <li>
                <a class="job" href=format!("/watch?site={}", f.id)>
                    <span class="t">"Watch the cameras"</span>
                    <span>"Live, and the day's videos."</span>
                </a>
            </li>
            <li>{camera}</li>
        </ul>
    }
}

/// Anywhere else (the server's page): the way in, and how the home is reached at home.
fn outside() -> impl IntoView {
    view! {
        <h1>"Old Phone Home Cam"</h1>
        <p class="lead">"Home security cameras. The videos stay at home."</p>
        <a class="button wide" href="/watch">"Watch your home"</a>
        <div class="empty">
            <h2>"At home?"</h2>
            <p>"On the home Wi-Fi, open Old Phone Home Cam at the home computer's address to watch without logging in, or to use this device as a camera. The owner sees that address in the home's details, under Open at home."</p>
        </div>
    }
}
