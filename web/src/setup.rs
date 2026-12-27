//! The first time, in a browser on the home computer itself (docs/design/05-start.md, Set up): the
//! home's name and its owner password. The home computer says when that's so (`/api/me`, `setup`).

use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::util;
use crate::watch::focus_soon;

/// `site`: the home's id, for the owner's session this browser keeps.
#[component]
pub fn SetUp(site: String) -> impl IntoView {
    let (name, password, again) = (RwSignal::new("Home".to_string()), RwSignal::new(String::new()), RwSignal::new(String::new()));
    let (shown, busy) = (RwSignal::new(false), RwSignal::new(false));
    let error = RwSignal::new(None::<(&'static str, String)>);
    // the address for the phones, once done
    let done = RwSignal::new(None::<Option<String>>);
    let site = StoredValue::new(site);
    let submit = move |e: leptos::ev::SubmitEvent| {
        e.prevent_default();
        if busy.get_untracked() {
            return;
        }
        let n = name.with_untracked(|n| n.trim().to_string());
        let wrong = if n.is_empty() {
            Some(("home-name", "⚠ Give your home a name."))
        } else if password.with_untracked(|p| p.chars().count()) < 10 {
            Some(("home-pw", "⚠ Use at least 10 characters."))
        } else if password.get_untracked() != again.get_untracked() {
            Some(("home-pw2", "⚠ The two passwords differ."))
        } else {
            None
        };
        if let Some((id, why)) = wrong {
            error.set(Some((id, why.into())));
            return focus_soon(format!("#{id}"));
        }
        error.set(None);
        busy.set(true);
        let body = serde_json::json!({ "name": n, "password": password.get_untracked() }).to_string();
        spawn_local(async move {
            let r = util::fetch_text("/api/setup", Some(&body)).await;
            busy.set(false);
            match r.and_then(|t| serde_json::from_str::<serde_json::Value>(&t).map_err(|e| e.to_string())) {
                Ok(v) => {
                    util::local_set(&format!("hc_owner:{}", site.get_value()), v["session"].as_str().unwrap_or_default());
                    crate::net::forget_me();
                    // the plain address is short enough to type on a phone
                    let urls = v["urls"].as_array().cloned().unwrap_or_default();
                    done.set(Some(urls.iter().filter_map(|u| u.as_str()).find(|u| u.starts_with("http://")).map(String::from)));
                    focus_soon("#page-title");
                }
                Err(e) => error.set(Some(("home-name", format!("⚠ Couldn't set it up: {e}.")))),
            }
        });
    };
    let field = move |id: &'static str, label: &'static str, value: RwSignal<String>, secret: bool, complete: &'static str| {
        view! {
            <div class="field">
                <label for=id>{label}</label>
                <input id=id type=move || if secret && !shown.get() { "password" } else { "text" } autocomplete=complete maxlength=if secret { "200" } else { "60" }
                    aria-describedby=format!("{id}-err") aria-invalid=move || error.with(|e| e.as_ref().is_some_and(|e| e.0 == id)).to_string()
                    prop:value=move || value.get() on:input=move |e| value.set(event_target_value(&e)) />
                <p class="field-error" id=format!("{id}-err") role="alert">{move || error.get().filter(|e| e.0 == id).map(|e| e.1)}</p>
            </div>
        }
    };
    move || match done.get() {
        None => view! {
            <h1 id="page-title" tabindex="-1">"Set up your home"</h1>
            <p class="lead">"This computer keeps your cameras' video."</p>
            <form class="panel" novalidate on:submit=submit>
                {field("home-name", "What the family will call it", name, false, "off")}
                {field("home-pw", "Owner password", password, true, "new-password")}
                {field("home-pw2", "The same password again", again, true, "new-password")}
                <label class="check"><input type="checkbox" prop:checked=move || shown.get() on:change=move |e| shown.set(event_target_checked(&e)) />"Show passwords"</label>
                <p class="hint">"It adds cameras and changes settings. At home the family watches without it. Keep it somewhere safe: nobody can send you a new one."</p>
                <div class="actions">
                    <button type="submit" disabled=busy aria-busy=move || busy.get().to_string()>{move || if busy.get() { "Setting up…" } else { "Set up" }}</button>
                </div>
            </form>
        }
        .into_any(),
        Some(address) => view! {
            <h1 id="page-title" tabindex="-1">{format!("{} is ready", name.get_untracked().trim())}</h1>
            <p class="lead">"Now add a camera: an old phone, a laptop, or a Wi-Fi camera you have."</p>
            {address.map(|a| view! {
                <div class="panel">
                    <h2>"On your phone"</h2>
                    <p>"On the same Wi-Fi, open this address in its browser. Choose “Use this device as a camera”, or watch."</p>
                    <p class="home-address"><strong>{a}</strong></p>
                </div>
            })}
            <ul class="jobs">
                <li><a class="job" href="/watch"><span class="t">"Go to your home"</span><span>"Watch, and add a Wi-Fi camera."</span></a></li>
            </ul>
        }
        .into_any(),
    }
}
