//! The first time, in a browser on the home computer itself: the
//! home's name and its owner password. The home computer says when that's so (`/api/me`, `setup`).

use crate::locales::{fill, w};

use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::util;
use crate::watch::{focus_soon, icon};

/// `home_id`: the home's id, for the owner's login this browser keeps.
#[component]
pub fn SetUp(home_id: String) -> impl IntoView {
    let (name, password, again) = (RwSignal::new(w().setup.home.to_string()), RwSignal::new(String::new()), RwSignal::new(String::new()));
    let (shown, busy) = (RwSignal::new(false), RwSignal::new(false));
    let error = RwSignal::new(None::<(&'static str, String)>);
    // the address for the phones, once done
    let done = RwSignal::new(None::<Option<String>>);
    let home_id = StoredValue::new(home_id);
    let submit = move |e: leptos::ev::SubmitEvent| {
        e.prevent_default();
        if busy.get_untracked() {
            return;
        }
        let n = name.with_untracked(|n| n.trim().to_string());
        let wrong = if n.is_empty() {
            Some(("home-name", w().setup.give_your_home_a_name))
        } else if password.with_untracked(|p| p.chars().count()) < 10 {
            Some(("home-pw", w().setup.use_at_least_10_characters))
        } else if password.get_untracked() != again.get_untracked() {
            Some(("home-pw2", w().setup.the_two_passwords_differ))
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
                    util::local_set(&format!("hc_owner:{}", home_id.get_value()), v["login"].as_str().unwrap_or_default());
                    crate::net::forget_me();
                    // the plain address is short enough to type on a phone
                    let urls = v["urls"].as_array().cloned().unwrap_or_default();
                    done.set(Some(urls.iter().filter_map(|u| u.as_str()).find(|u| u.starts_with("http://")).map(String::from)));
                    focus_soon("#page-title");
                }
                Err(e) => {
                    error.set(Some(("home-go", fill(w().setup.that_didnt_work_try_again, &[("e", &e)]))));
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
            <h1 id="page-title" tabindex="-1">{w().setup.set_up_your_home}</h1>
            <p class="lead">{w().setup.this_computer_keeps_your_cameras}</p>
            <form novalidate on:submit=submit>
                {field("home-name", w().setup.name_of_the_home, w().setup.the_family_sees_it, name, "off")}
                {field("home-pw", w().setup.owner_password, w().setup.at_least_10_characters_its, password, "new-password")}
                {field("home-pw2", w().setup.the_same_password_again, "", again, "new-password")}
                <label class="check"><input type="checkbox" prop:checked=move || shown.get() on:change=move |e| shown.set(event_target_checked(&e)) />{w().setup.show_passwords}</label>
                <p class="field-error" role="alert">{move || error.get().filter(|e| e.0 == "home-go").map(|e| e.1)}</p>
                <button type="submit" id="home-go" class="wide" disabled=busy aria-busy=move || busy.get().to_string()>{move || if busy.get() { w().setup.setting_up } else { w().setup.set_up }}</button>
            </form>
        }
        .into_any(),
        Some(address) => view! {
            <h1 id="page-title" tabindex="-1">{fill(w().setup.ready, &[("name", &name.get_untracked().trim())])}</h1>
            <p class="lead">{w().setup.now_add_a_camera_an}</p>
            <ul class="jobs">
                <li><a class="job" rel="external" href="/watch"><span class="t">{w().shared.add_camera}</span><span class="l">{w().setup.the_next_page_says_how}</span>{icon::next()}</a></li>
            </ul>
            {address.map(|a| view! {
                <section class="apart">
                    <h2>{w().setup.watch_from_your_phone}</h2>
                    <p>{w().setup.on_the_same_wi_fi}</p>
                    <p class="home-address" translate="no">{a}</p>
                </section>
            })}
        }
        .into_any(),
    }
    }
}
