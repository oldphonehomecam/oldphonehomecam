//! Ready-made Wi-Fi cameras (docs/design/01-home.md, Add a Wi-Fi camera): found on the network or by
//! their address, their login, what they see, a name. At home only: the login goes to the home
//! computer, and stays there.

use crate::locales::{fill, w};

use domain::{Camera, WifiCamera, WifiFound, WifiLogin, WifiLook, WifiTrouble, WifiView};
use leptos::prelude::*;
use leptos::task::spawn_local;
use protocol::WifiAct;
use serde::de::DeserializeOwned;

use super::{Ctx, focus_soon, reason};
use crate::util::Res;

async fn ask<T: DeserializeOwned>(ctx: Ctx, what: WifiAct) -> Res<T> {
    let c = ctx.client.get_untracked().ok_or("disconnected")?;
    c.wifi(what).await
}

/// Why there's no video, and what to do.
fn trouble_words(t: WifiTrouble) -> &'static str {
    match t {
        WifiTrouble::Login => w().wifi.the_camera_refused_this_account,
        WifiTrouble::Away => w().wifi.nothing_answers_at_this_address,
        WifiTrouble::NoVideo => w().wifi.the_camera_answers_but_gives,
    }
}

#[derive(Clone, PartialEq)]
enum Step {
    Pick,
    Login { address: String, name: String },
    Name { views: Vec<WifiView>, login: WifiLogin },
    Done { id: String, names: Vec<String> },
}

/// The steps, in the "Add a camera" window. `on_close` gets the new camera's id.
#[component]
pub(super) fn AddWifi(on_close: Callback<Option<String>>, on_back: Callback<()>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let step = RwSignal::new(Step::Pick);
    let go = Callback::new(move |s: Step| {
        step.set(s);
        focus_soon("#wifi-title");
    });
    move || match step.get() {
        Step::Pick => view! { <Pick go=go on_back=on_back /> }.into_any(),
        Step::Login { address, name } => view! {
            <h3 id="wifi-title" tabindex="-1">{if name.is_empty() { address.clone() } else { name.clone() }}</h3>
            <LoginForm login_name=String::new() label=w().wifi.connect busy_label=w().wifi.connecting on_back=Callback::new(move |()| go.run(Step::Pick))
                submit=Callback::new(move |(login, answer): (WifiLogin, Callback<String>)| {
                    let (address, name) = (address.clone(), name.clone());
                    spawn_local(async move {
                        let look = ask::<WifiLook>(ctx, WifiAct::Look { address, login: login.clone() }).await;
                        answer.run(match look {
                            Ok(WifiLook { mut views, trouble: None }) if !views.is_empty() => {
                                if let [one] = &mut views[..] {
                                    one.name = name;
                                }
                                go.run(Step::Name { views, login });
                                return;
                            }
                            Ok(l) => fill(w().wifi.error, &[("error", &trouble_words(l.trouble.unwrap_or(WifiTrouble::NoVideo)))]),
                            Err(e) => fill(w().wifi.couldnt_connect, &[("value", &reason(&e))]),
                        });
                    });
                }) />
        }
        .into_any(),
        Step::Name { views, login } => view! { <Names views=views login=login go=go /> }.into_any(),
        Step::Done { id, names } => view! {
            <div class="qr-paired" role="status">
                <p class="paired-head" id="wifi-title" tabindex="-1"><i class="dot ok" aria-hidden="true"></i>{fill(w().wifi.added, &[("name", &names.join(w().shared.list_separator))])}</p>
                <p class="hint">{if names.len() > 1 {
                    w().wifi.the_home_computer_records_them
                } else {
                    w().wifi.the_home_computer_records_it
                }}</p>
                <div class="actions"><button type="button" on:click=move |_| on_close.run(Some(id.clone()))>{w().wifi.done}</button></div>
            </div>
        }
        .into_any(),
    }
}

/// The ones that answer on the network, or an address typed.
#[component]
fn Pick(go: Callback<Step>, on_back: Callback<()>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let found = RwSignal::new(None::<Res<Vec<WifiFound>>>);
    let address = RwSignal::new(String::new());
    let error = RwSignal::new("");
    let find = move || {
        found.set(None);
        spawn_local(async move {
            let f = ask(ctx, WifiAct::Find).await;
            found.try_set(Some(f));
        });
    };
    find();
    let next = move |e: leptos::ev::SubmitEvent| {
        e.prevent_default();
        let a = address.with_untracked(|a| a.trim().to_string());
        if a.is_empty() {
            error.set(w().wifi.type_the_cameras_address);
            return focus_soon("#wifi-address");
        }
        go.run(Step::Login { address: a, name: String::new() });
    };
    view! {
        <h3 id="wifi-title" tabindex="-1">{w().wifi.wi_fi_cameras_at_home}</h3>
        <div role="status">
            {move || match found.get() {
                None => view! { <p class="hint">{w().wifi.looking_for_cameras_on_your}</p> }.into_any(),
                Some(Err(e)) => view! { <p class="field-error">{fill(w().wifi.couldnt_look_for_them, &[("value", &reason(&e))])}</p> }.into_any(),
                Some(Ok(v)) if v.is_empty() => view! { <p class="hint">{w().wifi.no_camera_answered_some_dont}</p> }.into_any(),
                Some(Ok(v)) => view! {
                    <ul class="wifi-found">
                        {v.into_iter().map(|f| {
                            let name = if f.name.is_empty() { w().wifi.camera.to_string() } else { f.name.clone() };
                            let (address, called) = (f.address.clone(), f.name.clone());
                            view! {
                                <li><button type="button" class="secondary" disabled=f.added on:click=move |_| go.run(Step::Login { address: address.clone(), name: called.clone() })>
                                    <span class="name">{name}</span>
                                    <span class="hint">{if f.added { w().wifi.added_already.to_string() } else { f.address }}</span>
                                </button></li>
                            }
                        }).collect_view()}
                    </ul>
                }.into_any(),
            }}
        </div>
        <Show when=move || found.with(Option::is_some)>
            <button type="button" class="quiet" on:click=move |_| find()>{w().wifi.look_again}</button>
        </Show>
        <form novalidate on:submit=next>
            <div class="field">
                <label for="wifi-address">{w().wifi.camera_address}</label>
                <input id="wifi-address" type="text" autocomplete="off" autocapitalize="none" spellcheck="false" placeholder="192.168.1.30" aria-describedby="wifi-address-hint wifi-address-err" aria-invalid=move || (!error.get().is_empty()).to_string()
                    prop:value=move || address.get() on:input=move |e| { address.set(event_target_value(&e)); error.set(""); } />
                <p class="hint" id="wifi-address-hint">{w().wifi.its_own_app_shows_it}</p>
                <p class="field-error" id="wifi-address-err" role="alert">{error}</p>
            </div>
            <div class="actions">
                <button type="submit">{w().wifi.next}</button>
                <button type="button" class="quiet" on:click=move |_| on_back.run(())>{w().wifi.back}</button>
            </div>
        </form>
    }
}

/// The camera's own login. `submit` gets it, and how to say what went wrong.
#[component]
fn LoginForm(login_name: String, label: &'static str, busy_label: &'static str, submit: Callback<(WifiLogin, Callback<String>)>, on_back: Callback<()>) -> impl IntoView {
    let login_name = RwSignal::new(login_name);
    let password = RwSignal::new(String::new());
    let (shown, busy, error) = (RwSignal::new(false), RwSignal::new(false), RwSignal::new(String::new()));
    let send = move |e: leptos::ev::SubmitEvent| {
        e.prevent_default();
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        error.set(String::new());
        let answer = Callback::new(move |why: String| {
            busy.try_set(false);
            error.try_set(why);
        });
        submit.run((WifiLogin { login_name: login_name.with_untracked(|u| u.trim().to_string()), password: password.get_untracked() }, answer));
    };
    view! {
        <form novalidate on:submit=send>
            <div class="field">
                <label for="wifi-account">{w().wifi.account_name}</label>
                <input id="wifi-account" type="text" autocomplete="off" autocapitalize="none" spellcheck="false" aria-describedby="wifi-login-hint" prop:value=move || login_name.get() on:input=move |e| login_name.set(event_target_value(&e)) />
            </div>
            <div class="field">
                <label for="wifi-password">{w().shared.password}</label>
                // not one the browser should offer to keep: it's the camera's
                <input id="wifi-password" type=move || if shown.get() { "text" } else { "password" } autocomplete="new-password" aria-describedby="wifi-login-hint" prop:value=move || password.get() on:input=move |e| password.set(event_target_value(&e)) />
                <p class="hint" id="wifi-login-hint">{w().wifi.the_cameras_own_not_your}</p>
            </div>
            <label class="check"><input type="checkbox" prop:checked=move || shown.get() on:change=move |e| shown.set(event_target_checked(&e)) />{w().wifi.show_password}</label>
            <p class="field-error" role="alert">{error}</p>
            <div class="actions">
                <button type="submit" disabled=busy aria-busy=move || busy.get().to_string()>{move || if busy.get() { busy_label } else { label }}</button>
                <button type="button" class="quiet" on:click=move |_| on_back.run(())>{w().wifi.back}</button>
            </div>
        </form>
    }
}

/// What it sees, and the names. A recorder shows several: the owner picks.
#[component]
fn Names(views: Vec<WifiView>, login: WifiLogin, go: Callback<Step>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let several = views.len() > 1;
    let rows: Vec<_> = views.into_iter().map(|v| (RwSignal::new(true), RwSignal::new(v.name.clone()), StoredValue::new(v))).collect();
    let rows = StoredValue::new(rows);
    let (busy, error) = (RwSignal::new(false), RwSignal::new(String::new()));
    let picked = move || rows.with_value(|r| r.iter().filter(|(on, ..)| on.get()).count());
    let add = move |e: leptos::ev::SubmitEvent| {
        e.prevent_default();
        if busy.get_untracked() {
            return;
        }
        let chosen: Vec<_> =
            rows.with_value(|r| r.iter().enumerate().filter(|(_, (on, ..))| on.get_untracked()).map(|(i, (_, name, v))| (i, name.with_untracked(|n| n.trim().to_string()), v.get_value())).collect());
        if let Some((i, ..)) = chosen.iter().find(|c| c.1.is_empty()) {
            error.set(w().wifi.give_the_camera_a_name.into());
            return focus_soon(format!("#wifi-name-{i}"));
        }
        busy.set(true);
        error.set(String::new());
        let login = login.clone();
        spawn_local(async move {
            let (mut first, mut names) = (None, vec![]);
            for (i, name, v) in chosen {
                match ask::<String>(ctx, WifiAct::Add { view: v.view, small: v.small, size: v.size, login: login.clone(), name: name.clone(), camera: None }).await {
                    Ok(id) => {
                        first.get_or_insert(id);
                        names.push(name);
                        // done: not added again by another try
                        rows.with_value(|r| r[i].0.try_set(false));
                    }
                    Err(e) => {
                        error.try_set(fill(w().wifi.couldnt_add, &[("name", &name), ("value", &reason(&e))]));
                        busy.try_set(false);
                        return;
                    }
                }
            }
            ctx.refresh();
            if let Some(id) = first {
                go.run(Step::Done { id, names });
            }
        });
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
                <button type="submit" disabled=move || busy.get() || picked() == 0 aria-busy=move || busy.get().to_string()>
                    {move || match (busy.get(), picked()) { (true, _) => w().wifi.adding.to_string(), (_, 2..) => fill(w().wifi.add_cameras, &[("n", &picked())]), _ => w().wifi.add_camera.into() }}
                </button>
                <button type="button" class="quiet" on:click=move |_| go.run(Step::Pick)>{w().wifi.back}</button>
            </div>
        </form>
    }
}

/// In a camera's settings, at home: that it's a Wi-Fi camera, what's wrong with it, and a new login.
#[component]
pub(super) fn WifiSetting(camera: Memo<Option<Camera>>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let this = RwSignal::new(None::<WifiCamera>);
    let open = RwSignal::new(false);
    let saved = RwSignal::new(false);
    let load = move || {
        let Some(id) = camera.with_untracked(|c| c.as_ref().map(|c| c.id.clone())) else { return };
        spawn_local(async move {
            if let Ok(all) = ask::<Vec<WifiCamera>>(ctx, WifiAct::List).await {
                this.try_set(all.into_iter().find(|w| w.camera == id));
            }
        });
    };
    // again when it comes or goes
    let online = Memo::new(move |_| camera.with(|c| c.as_ref().is_some_and(|c| c.online)));
    Effect::new(move |_| {
        online.track();
        if ctx.lan.get() && ctx.connected.get() {
            load();
        }
    });
    let form = move |wifi: WifiCamera| {
        let login_name = wifi.login_name.clone();
        let submit = Callback::new(move |(login, answer): (WifiLogin, Callback<String>)| {
            let wifi = wifi.clone();
            spawn_local(async move {
                let look = ask::<WifiLook>(ctx, WifiAct::Look { address: wifi.view.clone(), login: login.clone() }).await;
                let done = match look {
                    Ok(WifiLook { views, trouble: None }) if !views.is_empty() => {
                        let name = camera.with_untracked(|c| c.as_ref().map(|c| c.name.clone())).unwrap_or_default();
                        ask::<String>(ctx, WifiAct::Add { view: wifi.view, small: None, size: views[0].size, login, name, camera: Some(wifi.camera) }).await
                    }
                    Ok(l) => return answer.run(fill(w().wifi.error, &[("error", &trouble_words(l.trouble.unwrap_or(WifiTrouble::NoVideo)))])),
                    Err(e) => Err(e),
                };
                match done {
                    Ok(_) => {
                        saved.try_set(true);
                        open.try_set(false);
                        load();
                    }
                    Err(e) => answer.run(fill(w().wifi.couldnt_save, &[("value", &reason(&e))])),
                }
            });
        });
        view! { <LoginForm login_name=login_name label=w().shared.save busy_label=w().wifi.checking submit=submit on_back=Callback::new(move |()| open.set(false)) /> }
    };
    move || {
        this.get().map(|camera| {
            let trouble = camera.trouble;
            view! {
                <section class="panel wifi-setting" aria-labelledby="wifi-set-title">
                    <h2 id="wifi-set-title">{w().wifi.wi_fi_camera}</h2>
                    <p>{fill(w().wifi.at_the_home_computer_records, &[("value", &camera.address)])}</p>
                    {move || trouble.filter(|_| !open.get()).map(|t| view! { <p class="field-error">{fill(w().wifi.error, &[("error", &trouble_words(t))])}</p> })}
                    {move || if open.get() { form(camera.clone()).into_any() } else {
                        view! {
                            <div class="actions">
                                <button type="button" class="secondary" on:click=move |_| { saved.set(false); open.set(true); focus_soon("#wifi-account"); }>{w().wifi.change_its_login}</button>
                                <Show when=move || saved.get()><span class="done" role="status">{w().wifi.saved}</span></Show>
                            </div>
                        }.into_any()
                    }}
                </section>
            }
        })
    }
}
