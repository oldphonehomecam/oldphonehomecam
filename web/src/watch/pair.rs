//! Adding a camera: what to do on the old phone, step by step, and here the moment it asks to join (at
//! home) or is in (the cloud, by a code that renews itself). In a window over the page; on a home with no
//! camera yet the steps are the page. At home also a ready-made Wi-Fi camera (wifi.rs).

use std::collections::HashSet;

use leptos::prelude::*;
use leptos::task::spawn_local;
use serde::Deserialize;
use wasm_bindgen::JsCast;

use super::cam::JoinRequest;
use super::day::DayVideos;
use super::parts::Ask;
use super::place::PlaceQuestions;
use super::time::midnight;
use super::wifi::AddWifi;
use super::{Ctx, HomeCtx, focus_soon, icon, reason, visible};
use crate::layer::Layer;
use crate::{Found, start, util};

#[derive(Deserialize, Clone, Debug)]
struct QrPair {
    #[serde(default)]
    expires_at: u64,
    qr_size: usize,
    qr_rows: Vec<String>,
}

/// The code's dark squares, as one path.
fn qr_path(rows: &[String]) -> String {
    use std::fmt::Write as _;
    let mut d = String::new();
    for (y, row) in rows.iter().enumerate() {
        for (x, ch) in row.bytes().enumerate() {
            if ch == b'1' {
                let _ = write!(d, "M{x},{y}h1v1h-1z");
            }
        }
    }
    d
}

/// The code for the old phone.
#[derive(Clone, Debug)]
enum Code {
    Loading,
    Ready(QrPair),
    /// this account can't add cameras
    Forbidden,
    Failed(String),
}

fn now_secs() -> u64 {
    (util::now_ms() / 1000).max(0) as u64
}

/// The cameras that are in: not those that wait.
fn cameras_in(home: HomeCtx) -> HashSet<String> {
    home.site.with(|s| s.cameras.iter().filter(|c| !c.pending).map(|c| c.id.clone()).collect())
}

/// While the steps are seen, read the list often: the camera shows up at once.
fn look_out(ctx: Ctx) {
    let turns = StoredValue::new(0u32);
    let timer = util::Interval::new(3_000, move || {
        if !visible() {
            return;
        }
        turns.update_value(|n| *n += 1);
        // a page left open for long asks less often
        if turns.get_value() < 200 || turns.get_value().is_multiple_of(5) {
            ctx.refresh();
        }
    });
    let timer = StoredValue::new_local(Some(timer));
    on_cleanup(move || timer.set_value(None));
}

/// Where this browser can be a camera of the home; none where it can't. At home the home computer says
/// its secure address.
fn this_device(ctx: Ctx, site: &str) -> RwSignal<Option<String>> {
    let href = RwSignal::new(None);
    if util::in_app() {
        return href;
    }
    if !ctx.lan.get_untracked() {
        href.set(Some(format!("/camera?site={site}")));
        return href;
    }
    spawn_local(async move {
        let found: Vec<Found> = crate::discover().await.unwrap_or_default();
        href.try_set(found.first().and_then(start::camera_href));
    });
    href
}

/// What to do on the old phone, and what's quiet beside it. `wifi`: a ready-made camera, at home.
#[component]
fn Steps(home: HomeCtx, wifi: Callback<()>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let at_home = ctx.lan.get_untracked();
    look_out(ctx);
    let here = this_device(ctx, &home.site.with_untracked(|s| s.id.clone()));
    // "open https://… on a laptop": of the address, only what has to be typed
    let laptop =
        move || here.get().filter(|_| at_home).map(|h| h.split("/camera").next().filter(|o| !o.is_empty()).map_or_else(|| util::window().location().origin().unwrap_or_default(), String::from));
    view! {
        {if at_home { view! { <HomeSteps home=home /> }.into_any() } else { view! { <CloudSteps home=home /> }.into_any() }}
        {move || laptop().map(|a| view! {
            <p class="also">"On a laptop, open "<b class="address" translate="no">{a}</b>" and choose “Use this device as a camera”."</p>
        })}
        <div class="actions else">
            {at_home.then(|| view! { <button type="button" class="quiet" on:click=move |_| wifi.run(())>"Add a Wi-Fi camera"</button> })}
            // a full load: the camera page reads its home from the address
            {move || here.get().map(|h| view! { <a class="button quiet" rel="external" href=h>"Use this device instead"</a> })}
        </div>
    }
}

#[component]
fn HomeSteps(home: HomeCtx) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let name = move || home.site.with(|s| s.name.clone());
    let address = move || home.health.with(|h| h.as_ref().and_then(|h| h.lan.iter().find_map(|u| u.strip_prefix("http://").map(|a| a.trim_end_matches('/').to_string()))));
    let waiting = Memo::new(move |_| home.site.with(|s| s.cameras.iter().filter(|c| c.pending).map(|c| c.id.clone()).collect::<Vec<_>>()));
    let first = Memo::new(move |_| waiting.with(|w| w.first().cloned()));
    let more = Memo::new(move |_| waiting.with(Vec::len).saturating_sub(1));
    view! {
        <ol class="steps">
            <li>"On the old phone, on this Wi-Fi, install Old Phone Home Cam from Google Play and open it."</li>
            <li>
                "Check that it says “Found "<span translate="no">{name}</span>"”. If it names another home, tap “Enter address manually”"
                {move || address().map(|a| view! { " and type "<b class="address" translate="no">{a}</b> })}"."
            </li>
            <li>"Give it a name and tap “Start camera”."</li>
        </ol>
        {move || match first.get().filter(|_| ctx.owner.get()) {
            Some(id) => view! { <JoinRequest home=home id=id more=more /> }.into_any(),
            None => view! { <p class="waits" role="status">{icon::unknown()}"Waiting for it…"</p> }.into_any(),
        }}
    }
}

#[component]
fn CloudSteps(home: HomeCtx) -> impl IntoView {
    let code = RwSignal::new(Code::Loading);
    let asking = StoredValue::new(false);
    let ask = Callback::new(move |()| {
        if asking.get_value() {
            return;
        }
        asking.set_value(true);
        let site = home.site.with_untracked(|s| s.id.clone());
        spawn_local(async move {
            let next = match util::fetch_method("POST", &format!("/api/homes/{site}/pair"), None).await {
                Ok((200, body)) => match serde_json::from_str::<QrPair>(&body) {
                    Ok(mut q) => {
                        if q.expires_at == 0 {
                            q.expires_at = now_secs().saturating_add(300);
                        }
                        Code::Ready(q)
                    }
                    Err(e) => Code::Failed(e.to_string()),
                },
                Ok((403, _)) => Code::Forbidden,
                Ok((_, why)) => Code::Failed(reason(why.trim())),
                Err(_) => Code::Failed("no answer".into()),
            };
            asking.try_set_value(false);
            // the one shown stays while it still works: the next try is seconds away
            code.try_update(|c| {
                if !matches!((&next, &*c), (Code::Failed(_), Code::Ready(q)) if q.expires_at > now_secs()) {
                    *c = next;
                }
            });
        });
    });
    ask.run(());
    // a new one a little before the old one ends (which works until then), while somebody sees it
    let timer = util::Interval::new(5_000, move || {
        if visible() && code.try_with_untracked(|c| matches!(c, Code::Ready(q) if now_secs() + 40 >= q.expires_at)) == Some(true) {
            ask.run(());
        }
    });
    let timer = StoredValue::new_local(Some(timer));
    on_cleanup(move || timer.set_value(None));
    view! {
        <ol class="steps">
            <li>"On the old phone, install Old Phone Home Cam from Google Play."</li>
            <li>"Open it, tap “I have a cloud account”, then “Scan QR code”."</li>
            <li>"Point it at this code:"</li>
        </ol>
        {move || match code.get() {
            Code::Loading => view! { <div class="qr-card"><div class="sk qr-sk" aria-hidden="true"></div></div><p class="hint" role="status">"Making the code…"</p> }.into_any(),
            Code::Ready(q) => {
                let size = q.qr_size + 8;
                view! {
                    <div class="qr-card">
                        <svg class="qr-svg" viewBox=format!("-4 -4 {size} {size}") role="img" aria-label="The code for the old phone">
                            <rect x="-4" y="-4" width=size height=size fill="#ffffff" />
                            <path d=qr_path(&q.qr_rows) fill="#000000" />
                        </svg>
                    </div>
                    <p class="hint">"It works for one phone. A new one comes by itself. The camera shows up here."</p>
                }
                .into_any()
            }
            Code::Forbidden => view! { <p class="field-error" role="alert">"This account can't add cameras now."</p> }.into_any(),
            Code::Failed(why) => view! {
                <p class="field-error" role="alert">{format!("⚠ The code didn't come: {why}.")}</p>
                <div class="actions"><button type="button" class="secondary" on:click=move |_| { code.set(Code::Loading); ask.run(()); }>"Try again"</button></div>
            }
            .into_any(),
        }}
    }
}

/// It's in: how to try it, where it is (when the cloud asks), and its first video when that comes.
#[component]
fn Added(home: HomeCtx, id: String, name: String, done: Callback<()>, another: Callback<()>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let since = util::now_ms() - 60_000;
    let d = DayVideos::follow(ctx, home, midnight(util::now_ms(), &home.site.with_untracked(|s| s.tz.clone())));
    // somebody tapped in this window: that doesn't hold a new video back here
    Effect::new(move |_| {
        if d.news(None) > 0 {
            d.show_news();
        }
    });
    let camera = id.clone();
    let first = Memo::new(move |was: Option<&Option<proto::Period>>| {
        was.cloned().flatten().or_else(|| d.all.with(|v| v.iter().rev().find(|v| v.p.camera == camera && v.p.start >= since && v.p.picture.is_some()).map(|v| v.p.clone())))
    });
    let pic = RwSignal::new(None::<String>);
    Effect::new(move |_| {
        let Some(hash) = first.get().and_then(|p| p.picture) else { return };
        let Some(c) = ctx.client.get_untracked() else { return };
        spawn_local(async move {
            if let Ok(url) = ctx.pics.url_res(&c, &hash).await {
                pic.try_set(Some(url));
            }
        });
    });
    focus_soon("#added");
    view! {
        <div class="added">
            <h3 id="added" tabindex="-1">{icon::fine()}<span><span translate="no">{name}</span>" is in. Walk past it to try."</span></h3>
            <PlaceQuestions home=home only=id />
            <div role="status">
                {move || first.with(Option::is_some).then(|| view! {
                    <figure class="first">{move || pic.get().map(|u| view! { <img src=u alt="" /> })}<figcaption>"It works: its first video is here."</figcaption></figure>
                })}
            </div>
            <div class="actions">
                <button type="button" on:click=move |_| done.run(())>"Done"</button>
                <button type="button" class="secondary" on:click=move |_| another.run(())>"Add another"</button>
            </div>
        </div>
    }
}

/// The window mod.rs opens. `on_close` closes it, and gets the camera that was added.
#[component]
pub(super) fn AddCameraModal(site_id: String, site_name: String, on_close: Callback<Option<String>>) -> impl IntoView {
    view! { <Window site_id=site_id site_name=site_name on_close=on_close wifi_first=false /> }
}

/// `on_close` takes away the history step the window came with, however it was opened.
#[component]
fn Window(site_id: String, site_name: String, on_close: Callback<Option<String>>, wifi_first: bool) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let home = HomeCtx::follow(ctx, site_id);
    let dialog = NodeRef::<leptos::html::Dialog>::new();
    let wifi = RwSignal::new(wifi_first);
    let before = StoredValue::new(untrack(|| cameras_in(home)));
    // the camera that came in meanwhile: (id, name)
    let added = RwSignal::new(None::<(String, String)>);
    Effect::new(move |_| {
        let new = home.site.with(|s| before.with_value(|b| s.cameras.iter().find(|c| !c.pending && !b.contains(&c.id)).map(|c| (c.id.clone(), c.name.clone()))));
        // a Wi-Fi camera has an end of its own
        if let Some((id, name)) = new.filter(|_| !wifi.get_untracked() && added.with_untracked(Option::is_none)) {
            ctx.frame.say(format!("{name} is in."), false);
            added.set(Some((id, name)));
            // what the cloud asks about it comes with the homes, read beside this list
            ctx.refresh();
        }
    });

    // what was typed is asked about before it goes: a step of its own in the history, so Back asks too
    let asking = RwSignal::new(false);
    let leaving = StoredValue::new(None::<Option<String>>);
    let typed = move || {
        let Some(d) = dialog.get_untracked() else { return false };
        let Ok(all) = d.query_selector_all("input:not([type=checkbox])") else { return false };
        (0..all.length()).filter_map(|i| all.item(i)).filter_map(|n| n.dyn_into::<web_sys::HtmlInputElement>().ok()).any(|i| !i.value().trim().is_empty())
    };
    let guard = Layer::new();
    let guard = guard.on_close(move || match leaving.get_value() {
        Some(added) => on_close.run(added),
        None if typed() => {
            // Back on the question means no
            asking.update(|a| *a = !*a);
            guard.open();
        }
        None => on_close.run(None),
    });
    let leave = Callback::new(move |id: Option<String>| {
        if guard.is_open_now() {
            leaving.set_value(Some(id));
            guard.close();
        } else {
            on_close.run(id);
        }
    });
    let close = move || if guard.is_open_now() && typed() { guard.close() } else { leave.run(None) };

    Effect::new(move |_| {
        if let Some(d) = dialog.get()
            && !d.open()
        {
            let _ = d.show_modal();
            focus_soon("#add-cam-title");
        }
    });
    // on the page beside it: the dialog itself, not something in it. Not once something is typed
    let beside = move |e: leptos::ev::MouseEvent| {
        if e.target().and_then(|t| t.dyn_into::<web_sys::HtmlDialogElement>().ok()).is_some() && !typed() {
            close();
        }
    };
    let keys = move |e: leptos::ev::KeyboardEvent| {
        if e.key() == "Escape" {
            e.prevent_default();
            close();
        }
    };
    let several = ctx.sites.with_untracked(|v| v.len() > 1);
    let to_wifi = Callback::new(move |()| {
        wifi.set(true);
        focus_soon("#wifi-title");
    });
    view! {
        <dialog class="modal" node_ref=dialog aria-labelledby="add-cam-title" on:click=beside on:keydown=keys
            on:cancel=move |e: web_sys::Event| { e.prevent_default(); close(); }
            on:input=move |_| if typed() { guard.open() }>
            <div class="modal-body">
                <div class="modal-head">
                    <h2 id="add-cam-title" tabindex="-1">"Add a camera"{several.then(|| view! { " to "<span translate="no">{site_name}</span> })}</h2>
                    <button type="button" id="add-cam-close" class="bare square" title="Close" aria-label="Close" on:click=move |_| close()>{icon::close()}</button>
                </div>
                <Show when=move || asking.get()>
                    <Ask question="Leave? What you typed is lost." keep="Stay" act="Leave" acting="Leaving…" busy=Signal::stored(false) error=Signal::stored(String::new())
                        on_keep=Callback::new(move |()| guard.close()) on_act=Callback::new(move |()| leave.run(None)) />
                </Show>
                {move || if let Some((id, name)) = added.get() {
                    let new = StoredValue::new(id.clone());
                    view! {
                        <Added home=home id=id name=name done=Callback::new(move |()| leave.run(Some(new.get_value())))
                            another=Callback::new(move |()| { before.set_value(untrack(|| cameras_in(home))); added.set(None); focus_soon("#add-cam-title"); }) />
                    }.into_any()
                } else if wifi.get() {
                    view! { <AddWifi on_close=leave on_back=Callback::new(move |()| { before.set_value(untrack(|| cameras_in(home))); wifi.set(false); focus_soon("#add-cam-title"); }) /> }.into_any()
                } else {
                    view! { <Steps home=home wifi=to_wifi /> }.into_any()
                }}
            </div>
        </dialog>
    }
}

/// A home with no camera yet: making the first one is what the page is for.
#[component]
pub(super) fn FirstCamera(home: HomeCtx, id: String) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let several = move || ctx.sites.with(|v| v.len() > 1);
    let id = StoredValue::new(id);
    let wifi = Layer::new().on_close(move || focus_soon(id.with_value(|i| format!("#{i}"))));
    let (site, name) = home.site.with_untracked(|s| (StoredValue::new(s.id.clone()), StoredValue::new(s.name.clone())));
    let steps = Memo::new(move |_| ctx.owner.get() && !ctx.is_read_only());
    let title = move || if several() { "No cameras here yet" } else { "Make your first camera" };
    move || {
        if steps.get() {
            view! {
                <section class="first-camera">
                    <h2 id=id.get_value() tabindex="-1">{title}</h2>
                    <Steps home=home wifi=Callback::new(move |()| wifi.open()) />
                    <Show when=move || wifi.is_open()>
                        <Window site_id=site.get_value() site_name=name.get_value() wifi_first=true on_close=Callback::new(move |_| wifi.close()) />
                    </Show>
                </section>
            }
            .into_any()
        } else if ctx.is_read_only() {
            view! { <section class="first-camera"><h2>"No cameras"</h2><p>"This account can't add any now."</p></section> }.into_any()
        } else {
            let here = this_device(ctx, &site.get_value());
            view! {
                <section class="first-camera">
                    <h2>"No cameras yet"</h2>
                    <p>"An old phone or laptop on this Wi-Fi can be one."</p>
                    {move || here.get().map(|h| view! { <div class="actions"><a class="button" rel="external" href=h>"Use this device as a camera"</a></div> })}
                </section>
            }
            .into_any()
        }
    }
}
