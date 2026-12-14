//! The owner's settings: a camera's, where the home keeps its video, new cameras to approve.

use leptos::prelude::*;
use leptos::task::spawn_local;
use proto::{Action, Between, Camera, CameraSettings, Keep, Places, SiteInfo};

use super::ClientSig;
use crate::client::Client;

#[component]
pub(super) fn Settings(site: String, cam: Camera, home_keep: Places, has_server: bool, client: ClientSig, removed: Callback<()>) -> impl IntoView {
    let s = cam.settings;
    // where its video is kept: the home's choice, or its own
    let (own, set_own) = signal(s.keep.is_some());
    let places = RwSignal::new(s.keep.unwrap_or(home_keep));
    let (name, set_name) = signal(cam.name.clone());
    let (every, set_every) = signal(match s.between {
        Between::Pictures { every_s } => every_s,
        _ => 0,
    });
    let (height, set_height) = signal(s.max_height);
    let (fps, set_fps) = signal(s.fps);
    let (pre, set_pre) = signal(s.pre_roll_s);
    let (post, set_post) = signal(s.post_roll_s);
    let (retired, set_retired) = signal(s.retired);
    let (note, set_note) = signal(String::new());
    let num = |e: &leptos::ev::Event| event_target_value(e).parse::<u32>().unwrap_or(0);
    // two clicks: no browser dialog
    let (sure, set_sure) = signal(false);
    let remove = {
        let (site, id) = (site.clone(), cam.id.clone());
        move |_| {
            if !sure.get_untracked() {
                set_sure.set(true);
                return;
            }
            let (site, id) = (site.clone(), id.clone());
            spawn_local(async move {
                let Some(c) = client.get_untracked() else { return };
                match c.act(Action::RemoveCamera { camera: cam_ref(&c, &site, &id) }).await {
                    Ok(()) => removed.run(()),
                    Err(e) => set_note.set(e),
                }
            });
        }
    };
    let save = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let settings = CameraSettings {
            between: if every.get_untracked() == 0 { Between::Nothing } else { Between::Pictures { every_s: every.get_untracked() } },
            max_height: height.get_untracked(),
            fps: fps.get_untracked().clamp(1, 30),
            audio: s.audio,
            pre_roll_s: pre.get_untracked().min(30),
            post_roll_s: post.get_untracked().min(30),
            keep: own.get_untracked().then(|| places.get_untracked()),
            retired: retired.get_untracked(),
        };
        let (site, id) = (site.clone(), cam.id.clone());
        spawn_local(async move {
            let Some(c) = client.get_untracked() else { return };
            match c.act(Action::SetCamera { camera: cam_ref(&c, &site, &id), name: name.get_untracked(), settings }).await {
                Ok(()) => set_note.set("saved".into()),
                Err(e) => set_note.set(e),
            }
        });
    };
    view! {
        <details class="settings"><summary>"Camera settings"</summary>
            <form on:submit=save>
                <label>"Name " <input prop:value=name on:input=move |e| set_name.set(event_target_value(&e)) /></label>
                <label>"Still every (s, 0 = none) " <input type="number" min="0" prop:value=every on:input=move |e| set_every.set(num(&e)) /></label>
                <label>"Height " <select on:change=move |e| set_height.set(num(&e)) prop:value=move || height.get().to_string()>
                    <option value="480">"480p"</option><option value="720">"720p"</option><option value="1080">"1080p"</option>
                </select></label>
                <label>"fps " <input type="number" min="1" max="30" prop:value=fps on:input=move |e| set_fps.set(num(&e)) /></label>
                <label>"Before (s) " <input type="number" min="0" max="30" prop:value=pre on:input=move |e| set_pre.set(num(&e)) /></label>
                <label>"After (s) " <input type="number" min="0" max="30" prop:value=post on:input=move |e| set_post.set(num(&e)) /></label>
                <fieldset class="keep">
                    <legend>"Video kept"</legend>
                    <label><input type="checkbox" prop:checked=move || !own.get() on:change=move |e| set_own.set(!event_target_checked(&e)) /> "as the home says"</label>
                    <Show when=move || own.get()>{places_boxes(places, has_server)}</Show>
                </fieldset>
                <label><input type="checkbox" prop:checked=retired on:change=move |e| set_retired.set(event_target_checked(&e)) /> "Retired: keep its recordings, stop counting it as offline"</label>
                <button type="submit">"Save"</button> <span class="note">{note}</span>
            </form>
            <p class="note">"Removing keeps its recordings; the camera must be approved again to come back."</p>
            <button class="plain small" on:click=remove>{move || if sure.get() { "Click again to remove this camera" } else { "Remove camera" }}</button>
        </details>
    }
}

/// Three boxes: where video is kept.
pub(super) fn places_boxes(places: RwSignal<Places>, has_server: bool) -> impl IntoView {
    let boxed = move |label: &'static str, get: fn(&Places) -> bool, set: fn(&mut Places, bool)| {
        view! { <label><input type="checkbox" prop:checked=move || places.with(get) on:change=move |e| places.update(|p| set(p, event_target_checked(&e))) /> {label}</label> }
    };
    view! {
        {boxed("on the camera", |p| p.camera, |p, v| p.camera = v)}
        {boxed("at home (the agent)", |p| p.home, |p, v| p.home = v)}
        {has_server.then(|| boxed("on the server", |p| p.server, |p, v| p.server = v))}
    }
}

/// Where the home's video is kept, and for how long (owner only).
#[component]
pub(super) fn Storage(site: SiteInfo, client: ClientSig, refresh: Callback<()>) -> impl IntoView {
    let (k, has_server) = (site.keep, site.server);
    let places = RwSignal::new(k.places);
    let (camera_days, set_camera_days) = signal(k.camera_days);
    let (home_days, set_home_days) = signal(k.home_days);
    let (server_days, set_server_days) = signal(k.server_days);
    let (camera_gb, set_camera_gb) = signal(k.camera_gb);
    let (note, set_note) = signal(String::new());
    let num = |e: &leptos::ev::Event| event_target_value(e).parse::<u32>().unwrap_or(0);
    let save = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let keep = Keep {
            places: places.get_untracked(),
            camera_days: camera_days.get_untracked(),
            home_days: home_days.get_untracked(),
            server_days: server_days.get_untracked(),
            camera_gb: camera_gb.get_untracked().max(1),
        };
        if !keep.places.somewhere(has_server) {
            return set_note.set("tick at least one place".into());
        }
        let site = site.id.clone();
        spawn_local(async move {
            let Some(c) = client.get_untracked() else { return };
            match c.act(Action::SetKeep { site, keep }).await {
                Ok(()) => {
                    set_note.set("saved".into());
                    refresh.run(());
                }
                Err(e) => set_note.set(e),
            }
        });
    };
    view! {
        <details class="storage"><summary>{move || format!("Video kept: {}", places_words(places.get(), has_server))}</summary>
            <form on:submit=save>
                <fieldset class="keep"><legend>"Where (a camera can choose otherwise)"</legend>{places_boxes(places, has_server)}</fieldset>
                <fieldset class="keep"><legend>"How long (days, 0 = until the disk is nearly full)"</legend>
                    <label>"camera " <input type="number" min="0" prop:value=camera_days on:input=move |e| set_camera_days.set(num(&e)) /></label>
                    <label>"home " <input type="number" min="0" prop:value=home_days on:input=move |e| set_home_days.set(num(&e)) /></label>
                    {has_server.then(|| view! { <label>"server " <input type="number" min="0" prop:value=server_days on:input=move |e| set_server_days.set(num(&e)) /></label> })}
                    <label>"most on a camera (GB) " <input type="number" min="1" prop:value=camera_gb on:input=move |e| set_camera_gb.set(num(&e)) /></label>
                </fieldset>
                <button type="submit">"Save"</button> <span class="note">{note}</span>
            </form>
            <p class="note">{if has_server { "Pictures and the list of periods always go to the home and the server; this is about the video." } else { "This home has no server: video stays on the cameras or at home." }}</p>
        </details>
    }
}

/// "at home and on the server"
pub(super) fn places_words(p: Places, has_server: bool) -> String {
    let mut w: Vec<&str> = vec![];
    if p.camera {
        w.push("on the camera");
    }
    if p.home {
        w.push("at home");
    }
    if p.server && has_server {
        w.push("on the server");
    }
    match w.len() {
        0 => "nowhere".into(),
        1 => w[0].into(),
        n => format!("{} and {}", w[..n - 1].join(", "), w[n - 1]),
    }
}

/// A camera as an owner action names it: through the server, with its site.
pub(super) fn cam_ref(c: &Client, site: &str, id: &str) -> String {
    if c.is_lan() { id.to_string() } else { format!("{site}/{id}") }
}

/// New cameras waiting for the owner: approve or remove.
#[component]
pub(super) fn Pending(site: SiteInfo, client: ClientSig, refresh: Callback<()>) -> impl IntoView {
    let waiting: Vec<Camera> = site.cameras.iter().filter(|c| c.pending).cloned().collect();
    let (note, set_note) = signal(String::new());
    let act = move |approve: bool, id: String| {
        let site = site.id.clone();
        spawn_local(async move {
            let Some(c) = client.get_untracked() else { return };
            let camera = cam_ref(&c, &site, &id);
            let a = if approve { Action::ApproveCamera { camera } } else { Action::RemoveCamera { camera } };
            match c.act(a).await {
                Ok(()) => refresh.run(()),
                Err(e) => set_note.set(e),
            }
        });
    };
    (!waiting.is_empty()).then(|| {
        view! {
            <div class="pending">
                <p><b>"New cameras want to join"</b> " (only approve ones you just set up)"</p>
                <ul>
                    {waiting.into_iter().map(|cam| {
                        let (a, b) = (act.clone(), act.clone());
                        let (i1, i2) = (cam.id.clone(), cam.id.clone());
                        view! {
                            <li>
                                {cam.name.clone()} {if cam.online { " · online now" } else { "" }} " "
                                <button on:click=move |_| a(true, i1.clone())>"Approve"</button>
                                <button class="plain small" on:click=move |_| b(false, i2.clone())>"Remove"</button>
                            </li>
                        }
                    }).collect_view()}
                </ul>
                <span class="error">{note}</span>
            </div>
        }
    })
}
