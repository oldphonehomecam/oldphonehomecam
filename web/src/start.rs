//! The start page `/` (docs/design/05-start.md): which home this is, and its two jobs.

use leptos::prelude::*;

use crate::setup::SetUp;
use crate::{Found, Sites, net, use_site, util};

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
    let Sites { found, searched, lan, signed_in, .. } = use_site();
    let home = move || found.get().into_iter().next();
    Effect::new(move |_| set_title(&home().map_or_else(|| "Old Phone Home Cam".into(), |f| format!("{} · Old Phone Home Cam", f.name))));
    // a new home, seen from the home computer itself
    let new = RwSignal::new(false);
    leptos::task::spawn_local(async move {
        new.try_set(net::me().await.is_ok_and(|m| m["setup"].as_bool() == Some(true)));
    });
    view! {
        <div class="start-page">
            {move || match (home(), searched.get(), lan.get(), signed_in.get()) {
                (Some(f), _, true, _) if new.get() => view! { <SetUp site=f.id /> }.into_any(),
                (Some(f), _, true, _) => at_home(&f).into_any(),
                (Some(_), _, false, true) | (None, true, false, true) => at_cloud(&found.get()).into_any(),
                (None, false, _, _) => view! { <h1>"Old Phone Home Cam"</h1><p class="lead">"Looking for your home…"</p> }.into_any(),
                _ => outside().into_any(),
            }}
        </div>
    }
}

/// Signed in on our server: watching, this device as a camera, and settings.
fn at_cloud(homes: &[Found]) -> impl IntoView {
    // several: every camera is on one page, and the camera page finds out where this device is
    let (title, site) = match homes {
        [one] => (one.name.clone(), format!("?site={}", one.id)),
        _ => ("Your cameras".into(), String::new()),
    };
    view! {
        <h1>{title}</h1>
        <p class="lead">"Signed in to your cloud account."</p>
        <ul class="jobs">
            <li>
                <a class="job" href=format!("/watch{site}")>
                    <span class="t">"Watch the cameras"</span>
                    <span>"Live, and the day's videos."</span>
                </a>
            </li>
            <li>
                <a class="job" href=format!("/camera{site}")>
                    <span class="t">"Use this device as a camera"</span>
                    <span>"Record what this phone or computer sees, straight to the cloud."</span>
                </a>
            </li>
            <li>
                <a class="job" href="/settings">
                    <span class="t">"Settings"</span>
                    <span>"Your cameras, password and plan."</span>
                </a>
            </li>
        </ul>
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

/// Anywhere else (the server's page, signed out): sign in to watch or add a camera, or use LAN at home.
fn outside() -> impl IntoView {
    view! {
        <h1>"Old Phone Home Cam"</h1>
        <p class="lead">"Turn an old phone into a home security camera."</p>
        <ul class="jobs">
            <li>
                <a class="job" href="/watch">
                    <span class="t">"Watch your home"</span>
                    <span>"Log in to watch live and review recordings."</span>
                </a>
            </li>
            <li>
                <a class="job" href="/camera">
                    <span class="t">"Use this device as a camera"</span>
                    <span>"Log in to connect this phone or computer straight to your home."</span>
                </a>
            </li>
        </ul>
        <div class="empty">
            <h2>"Self-hosting at home?"</h2>
            <p>"On your home Wi-Fi, open Old Phone Home Cam at your home computer's address to watch or add cameras without an account. The owner sees that address in Health, under Open at home."</p>
        </div>
    }
}
