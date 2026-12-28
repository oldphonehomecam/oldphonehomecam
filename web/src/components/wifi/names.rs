//! What a Wi-Fi camera sees, and its name.

use crate::actions::adding::named_views::NamedViews;
use crate::actions::homes::ctx::Ctx;
use crate::locales::{fill, w};
use crate::models::wifi_step::WifiStep;
use domain::{WifiLogin, WifiView};
use leptos::prelude::*;

/// What it sees, and the names. A recorder shows several: the owner picks.
#[component]
pub(crate) fn NameWifi(views: Vec<WifiView>, login: WifiLogin, go: Callback<WifiStep>) -> impl IntoView {
    let several = views.len() > 1;
    let n = NamedViews::new(expect_context::<Ctx>(), views, login, go);
    let NamedViews { rows, busy, error, .. } = n;
    let add = move |e: leptos::ev::SubmitEvent| {
        e.prevent_default();
        n.add();
    };
    view! {
        <h3 id="wifi-title" tabindex="-1">{if several { w().wifi.which_ones_to_record } else { w().wifi.this_is_what_it_sees }}</h3>
        <form novalidate on:submit=add>
            <div class="wifi-views" class:several=several>
                {rows.with_value(|r| r.iter().enumerate().map(|(i, &(on, name, v))| view! {
                    <div class="wifi-view">
                        <img src=v.with_value(|v| format!("data:image/jpeg;base64,{}", v.picture)) alt=w().wifi.what_the_camera_sees_now />
                        {several.then(|| view! { <label class="check"><input type="checkbox" prop:checked=move || on.get() on:change=move |e| on.set(event_target_checked(&e)) />{w().wifi.record_it}</label> })}
                        <div class="field">
                            <label for=format!("wifi-name-{i}")>{w().wifi.camera_name}</label>
                            <input id=format!("wifi-name-{i}") type="text" maxlength="60" disabled=move || !on.get() aria-describedby="wifi-name-hint" prop:value=move || name.get() on:input=move |e| name.set(event_target_value(&e)) />
                        </div>
                    </div>
                }).collect_view())}
            </div>
            <p class="hint" id="wifi-name-hint">{w().wifi.where_it_is_like_front}</p>
            <p class="field-error" role="alert">{error}</p>
            <div class="actions">
                <button type="submit" disabled=move || busy.get() || n.picked() == 0 aria-busy=move || busy.get().to_string()>
                    {move || match (busy.get(), n.picked()) { (true, _) => w().wifi.adding.to_string(), (_, 2..) => fill(w().wifi.add_cameras, &[("n", &n.picked())]), _ => w().wifi.add_camera.into() }}
                </button>
                <button type="button" class="quiet" on:click=move |_| go.run(WifiStep::Pick)>{w().wifi.back}</button>
            </div>
        </form>
    }
}
