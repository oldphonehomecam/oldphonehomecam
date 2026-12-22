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
    let Sites { found, searched, lan, signed_in, .. } = use_site();
    let home = move || found.get().into_iter().next();
    Effect::new(move |_| set_title(&home().map_or_else(|| "Old Phone Home Cam".into(), |f| format!("{} · Old Phone Home Cam", f.name))));
    view! {
        <div class="start-page">
            {move || match (home(), searched.get(), lan.get(), signed_in.get()) {
                (Some(f), _, true, _) => at_home(&f).into_any(),
                (Some(_), _, false, true) => at_cloud(&found.get()).into_any(),
                (None, false, _, _) => view! { <h1>"Old Phone Home Cam"</h1><p class="lead">"Looking for your home…"</p> }.into_any(),
                _ => outside().into_any(),
            }}
        </div>
    }
}

/// Signed in on the cloud server: show the user's home(s) with both Watch and Camera actions.
fn at_cloud(homes: &[Found]) -> impl IntoView {
    let list = StoredValue::new(homes.to_vec());
    let multi = homes.len() > 1;
    let selected = RwSignal::new(homes.first().map_or_else(String::new, |f| f.id.clone()));
    let current = move || list.with_value(|v| v.iter().find(|f| f.id == selected.get()).or_else(|| v.first()).cloned());
    let title = move || current().map_or_else(|| "Your homes".into(), |f| f.name);
    let watch_href = move || current().map_or_else(|| "/watch".into(), |f| format!("/watch?site={}", f.id));
    let cam_href = move || current().map_or_else(|| "/camera".into(), |f| format!("/camera?site={}", f.id));
    let options = homes.to_vec();
    view! {
        <h1>{title}</h1>
        <p class="lead">"Signed in to your cloud account."</p>
        {multi.then(move || view! {
            <div class="field">
                <label for="home-pick">"Home"</label>
                <select id="home-pick" on:change=move |e| selected.set(event_target_value(&e))>
                    {options.into_iter().map(|f| {
                        let id = f.id.clone();
                        view! { <option value=id>{f.name}</option> }
                    }).collect_view()}
                </select>
            </div>
        })}
        <ul class="jobs">
            <li>
                <a class="job" href=watch_href>
                    <span class="t">"Watch the cameras"</span>
                    <span>"Live, and the day's videos."</span>
                </a>
            </li>
            <li>
                <a class="job" href=cam_href>
                    <span class="t">"Use this device as a camera"</span>
                    <span>"Record what this phone or computer sees, straight to your cloud home."</span>
                </a>
            </li>
            <li>
                <a class="job" href="/account">
                    <span class="t">"Account & homes"</span>
                    <span>"Plan, storage usage, add or manage homes, and data export."</span>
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
