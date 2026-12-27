//! The first time, in a browser on the home computer itself: the
//! home's name and its owner password. The home computer says when that's so (`/api/me`, `setup`).

use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::util;
use crate::watch::{focus_soon, icon};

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
                Err(e) => {
                    error.set(Some(("home-go", format!("⚠ That didn't work: {e}. Try again."))));
                    focus_soon("#home-go");
                }
            }
        });
    };
    let field = move |id: &'static str, label: &'static str, hint: &'static str, value: RwSignal<String>, complete: &'static str| {
        let secret = complete == "new-password";
        view! {
            <div class="field">
                <label for=id>{label}</label>
                {(!hint.is_empty()).then(|| view! { <p class="hint" id=format!("{id}-hint")>{hint}</p> })}
                <input id=id type=move || if secret && !shown.get() { "password" } else { "text" } autocomplete=complete maxlength=if secret { "200" } else { "60" }
                    aria-describedby=format!("{id}-hint {id}-err") aria-invalid=move || error.with(|e| e.as_ref().is_some_and(|e| e.0 == id)).to_string()
                    prop:value=move || value.get() on:input=move |e| value.set(event_target_value(&e)) />
                <p class="field-error" id=format!("{id}-err") role="alert">{move || error.get().filter(|e| e.0 == id).map(|e| e.1)}</p>
            </div>
        }
    };
    move || {
        match done.get() {
        None => view! {
            <h1 id="page-title" tabindex="-1">"Set up your home"</h1>
            <p class="lead">"This computer keeps your cameras' videos."</p>
            <form novalidate on:submit=submit>
                {field("home-name", "Name of the home", "The family sees it.", name, "off")}
                {field("home-pw", "Owner password", "At least 10 characters. It's for adding cameras and changing settings; watching at home needs none. Keep it somewhere safe: nobody can send you a new one.", password, "new-password")}
                {field("home-pw2", "The same password again", "", again, "new-password")}
                <label class="check"><input type="checkbox" prop:checked=move || shown.get() on:change=move |e| shown.set(event_target_checked(&e)) />"Show passwords"</label>
                <p class="field-error" role="alert">{move || error.get().filter(|e| e.0 == "home-go").map(|e| e.1)}</p>
                <button type="submit" id="home-go" class="wide" disabled=busy aria-busy=move || busy.get().to_string()>{move || if busy.get() { "Setting up…" } else { "Set up" }}</button>
            </form>
        }
        .into_any(),
        Some(address) => view! {
            <h1 id="page-title" tabindex="-1">{format!("{} is ready", name.get_untracked().trim())}</h1>
            <p class="lead">"Now add a camera: an old phone, a laptop, or a Wi-Fi camera you have."</p>
            <ul class="jobs">
                <li><a class="job" rel="external" href="/watch"><span class="t">"Add a camera"</span><span class="l">"The next page says how, step by step."</span>{icon::next()}</a></li>
            </ul>
            {address.map(|a| view! {
                <section class="apart">
                    <h2>"Watch from your phone"</h2>
                    <p>"On the same Wi-Fi, open this address in its browser:"</p>
                    <p class="home-address" translate="no">{a}</p>
                </section>
            })}
        }
        .into_any(),
    }
    }
}
