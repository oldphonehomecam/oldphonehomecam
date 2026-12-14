//! The owner's settings: a camera's, and where the home keeps its video.

use leptos::prelude::*;
use leptos::task::spawn_local;
use proto::{Action, Between, Camera, CameraSettings, Keep, Places};

use super::{ClientSig, Ctx, HomeCtx, focus_soon, reason};
use crate::client::Client;
use crate::util;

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

/// The Video kept form as typed: days and GB as text (empty days: no limit).
#[derive(Clone, PartialEq, Eq, Debug)]
struct Draft {
    places: Places,
    days: [String; 3],
    camera_gb: String,
}

impl Draft {
    fn of(k: &Keep) -> Self {
        let days = |d: u32| if d == 0 { String::new() } else { d.to_string() };
        Self { places: k.places, days: [days(k.camera_days), days(k.home_days), days(k.server_days)], camera_gb: k.camera_gb.to_string() }
    }
}

/// The three places, in their order: (word in the closed row, label, hint, "deletes video … <where>").
const PLACES: [(&str, &str, &str, &str); 3] = [
    ("Cameras", "On each camera", "In the camera's own storage.", "on each camera"),
    ("Home", "At home", "On the home computer.", "at home"),
    ("Server", "On the server", "A copy outside the home, safe if the home computer breaks.", "on the server"),
];

const fn ticked(p: Places, i: usize) -> bool {
    [p.camera, p.home, p.server][i]
}

const fn tick(p: &mut Places, i: usize, on: bool) {
    *[&mut p.camera, &mut p.home, &mut p.server][i] = on;
}

/// A days field: empty is no limit (0); otherwise a whole number of 1 or more.
fn parse_days(t: &str) -> Option<u32> {
    let t = t.trim();
    if t.is_empty() { Some(0) } else { t.parse().ok().filter(|&d| d >= 1) }
}

/// "At home and on the server" (places in their order).
fn places_line(p: Places, has_server: bool) -> String {
    let w: Vec<&str> = [(p.camera, "on each camera"), (p.home, "at home"), (p.server && has_server, "on the server")].into_iter().filter(|x| x.0).map(|x| x.1).collect();
    let s = match w.as_slice() {
        [] => "nowhere".to_string(),
        [one] => (*one).to_string(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    };
    let mut c = s.chars();
    c.next().map_or_default(|f| f.to_uppercase().chain(c).collect())
}

/// "Home: until space runs low · Server: 30 days"
fn limits_line(k: &Keep, has_server: bool) -> String {
    let days = [k.camera_days, k.home_days, k.server_days];
    (0..3)
        .filter(|&i| ticked(k.places, i) && (i < 2 || has_server))
        .map(|i| {
            let d = match days[i] {
                0 if i == 0 => String::new(),
                0 => "until space runs low".into(),
                1 => "1 day".into(),
                n => format!("{n} days"),
            };
            match (i, d.is_empty()) {
                (0, true) => format!("Cameras: up to {} GB each", k.camera_gb),
                (0, false) => format!("Cameras: {d}, up to {} GB each", k.camera_gb),
                _ => format!("{}: {d}", PLACES[i].0),
            }
        })
        .collect::<Vec<_>>()
        .join(" · ")
}

/// The Video kept form's state: what is saved, what is typed, and how saving goes.
#[derive(Clone, Copy)]
struct KeepForm {
    ctx: Ctx,
    home: HomeCtx,
    has_server: Memo<bool>,
    saved: RwSignal<Keep>,
    draft: RwSignal<Draft>,
    /// the typed form differs from what is saved
    dirty: Memo<bool>,
    saving: RwSignal<bool>,
    /// a form error: under the places (None), or under a field (Some(0..3) days, Some(3) GB)
    error: RwSignal<Option<(Option<usize>, &'static str)>>,
    failed: RwSignal<String>,
    /// "✓ Saved." for 4 s: the newest save's number, 0 when gone
    done: RwSignal<u32>,
    save_btn: NodeRef<leptos::html::Button>,
    uid: StoredValue<String>,
}

impl KeepForm {
    fn new(ctx: Ctx, home: HomeCtx) -> Self {
        let site = home.site;
        let saved = RwSignal::new(site.with_untracked(|s| s.keep));
        let draft = RwSignal::new(Draft::of(&saved.get_untracked()));
        // the list says what is saved; edits not saved yet stay
        Effect::new(move |_| {
            let k = site.with(|s| s.keep);
            if k != saved.get_untracked() {
                let clean = draft.with_untracked(|d| *d == Draft::of(&saved.get_untracked()));
                saved.set(k);
                if clean {
                    draft.set(Draft::of(&k));
                }
            }
        });
        Self {
            ctx,
            home,
            has_server: Memo::new(move |_| site.with(|s| s.server)),
            saved,
            draft,
            dirty: Memo::new(move |_| draft.with(|d| *d != Draft::of(&saved.get()))),
            saving: RwSignal::new(false),
            error: RwSignal::new(None),
            failed: RwSignal::new(String::new()),
            done: RwSignal::new(0),
            save_btn: NodeRef::new(),
            uid: StoredValue::new(format!("keep-{}", util::random_id(6))),
        }
    }

    /// A unique element id for a part of this form.
    fn id(self, part: &str) -> String {
        format!("{}-{part}", self.uid.get_value())
    }

    /// The place is offered here (the server's only when the home has one).
    fn offered(self, i: usize) -> bool {
        i < 2 || self.has_server.get()
    }

    /// Limits stricter than saved: saving deletes video.
    fn warnings(self) -> Vec<String> {
        let (d, k) = (self.draft.get(), self.saved.get());
        let old = [k.camera_days, k.home_days, k.server_days];
        let mut v: Vec<String> = (0..3)
            .filter(|&i| ticked(d.places, i) && self.offered(i))
            .filter_map(|i| parse_days(&d.days[i]).filter(|&n| n > 0 && (old[i] == 0 || n < old[i])).map(|n| (i, n)))
            .map(|(i, n)| format!("Saving deletes video older than {n} {} {}.", if n == 1 { "day" } else { "days" }, PLACES[i].3))
            .collect();
        if d.places.camera
            && let Ok(g) = d.camera_gb.trim().parse::<u32>()
            && g >= 1
            && g < k.camera_gb
        {
            v.push(format!("Cameras may delete their oldest video to fit in {g} GB."));
        }
        v
    }

    /// Why saving can't be done now.
    fn blocked(self) -> Option<&'static str> {
        self.home.blocked(self.ctx).map(|lost| if lost { "Not connected. You can save when the connection is back." } else { "The home is offline. You can save when it's back." })
    }

    /// The form as a setting to save, or the first thing wrong with it.
    fn check(self) -> Result<Keep, (Option<usize>, &'static str)> {
        let (d, k) = (self.draft.get_untracked(), self.saved.get_untracked());
        let has_server = self.has_server.get_untracked();
        if !d.places.somewhere(has_server) {
            return Err((None, "⚠ Pick at least one place."));
        }
        let old = [k.camera_days, k.home_days, k.server_days];
        let mut days = [0; 3];
        for i in 0..3 {
            days[i] = match parse_days(&d.days[i]) {
                Some(n) => n,
                None if ticked(d.places, i) && self.offered(i) => return Err((Some(i), "⚠ Use a whole number of days, or leave it empty.")),
                None => old[i],
            };
        }
        let camera_gb = match d.camera_gb.trim().parse::<u32>() {
            Ok(g) if g >= 1 => g,
            _ if d.places.camera => return Err((Some(3), "⚠ Use at least 1 GB.")),
            _ => k.camera_gb,
        };
        Ok(Keep { places: d.places, camera_days: days[0], home_days: days[1], server_days: days[2], camera_gb })
    }

    fn save(self) {
        if self.saving.get_untracked() || self.blocked().is_some() {
            return;
        }
        self.failed.set(String::new());
        let keep = match self.check() {
            Ok(k) => k,
            Err(e) => {
                self.error.set(Some(e));
                focus_soon(format!("#{}", self.id(&e.0.map_or_else(|| "place-0".into(), |i| if i == 3 { "gb".into() } else { format!("days-{i}") }))));
                return;
            }
        };
        self.error.set(None);
        let Some(c) = self.ctx.client.get_untracked() else { return };
        let site = self.home.site.with_untracked(|s| s.id.clone());
        self.saving.set(true);
        spawn_local(async move {
            match c.act(Action::SetKeep { site, keep }).await {
                Ok(()) => {
                    self.saved.try_set(keep);
                    self.draft.try_set(Draft::of(&keep));
                    let n = self.done.try_update(|n| {
                        *n += 1;
                        *n
                    });
                    self.ctx.frame.say("Video kept saved.", false);
                    self.ctx.refresh();
                    spawn_local(async move {
                        util::sleep(4_000).await;
                        self.done.try_update(|d| {
                            if Some(*d) == n {
                                *d = 0;
                            }
                        });
                    });
                }
                Err(e) => {
                    self.failed.try_set(format!("⚠ Couldn't save: {}. Your changes are still here; try again.", reason(&e)));
                }
            }
            self.saving.try_set(false);
            // the button was disabled while saving: focus goes back to it
            request_animation_frame(move || {
                if let Some(b) = self.save_btn.get_untracked() {
                    let _ = b.focus();
                }
            });
        });
    }

    fn cancel(self) {
        self.draft.set(Draft::of(&self.saved.get_untracked()));
        self.error.set(None);
        self.failed.set(String::new());
        focus_soon(format!("#{}", self.id("place-0")));
    }

    /// The error under `at` (see `error`), with its element id.
    fn error_line(self, at: Option<usize>, id: String) -> impl IntoView {
        move || self.error.get().filter(|e| e.0 == at).map(|e| view! { <p class="field-error" id=id.clone()>{e.1}</p> })
    }

    fn invalid(self, at: usize) -> impl Fn() -> String + Copy {
        move || self.error.with(|e| e.is_some_and(|e| e.0 == Some(at))).to_string()
    }
}

/// Where the home's video is kept, and for how long (owner only): a fold row that shows the
/// saved setting, and opens to the form. Saving keeps it open.
#[component]
pub(super) fn VideoKept(home: HomeCtx) -> impl IntoView {
    let f = KeepForm::new(expect_context::<Ctx>(), home);
    let open = RwSignal::new(false);
    view! {
        <div class="fold">
            <button class="bare fold-head" aria-expanded=move || open.get().to_string() aria-controls=f.id("form") on:click=move |_| open.update(|o| *o = !*o)>
                <span class="text">
                    <span class="title">"Video kept" <Show when=move || f.dirty.get()>" "<span class="badge warn">"Not saved"</span></Show></span>
                    <span class="l1">{move || places_line(f.saved.get().places, f.has_server.get())}</span>
                    <span class="sub">{move || limits_line(&f.saved.get(), f.has_server.get())}</span>
                </span>
                <span class="fold-hint">{move || if open.get() { "Hide ▴" } else { "Details ▾" }}</span>
            </button>
            <Show when=move || open.get()>
                <KeepFormView f=f />
            </Show>
        </div>
    }
}

#[component]
fn KeepFormView(f: KeepForm) -> impl IntoView {
    let save = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        f.save();
    };
    view! {
        <form class="keep-form" id=f.id("form") novalidate on:submit=save>
            <fieldset class="all" disabled=move || f.saving.get()>
                <fieldset aria-describedby=format!("{} {}", f.id("where-hint"), f.id("where-err"))>
                    <legend>"Where to keep video"</legend>
                    <p class="hint" id=f.id("where-hint")>"A camera can choose its own places in its settings."</p>
                    <PlaceRow f=f i=0 />
                    <PlaceRow f=f i=1 />
                    {move || f.has_server.get().then(|| view! { <PlaceRow f=f i=2 /> })}
                    {f.error_line(None, f.id("where-err"))}
                </fieldset>
                <p class="hint">"Leave days empty to keep video until space runs low; then the oldest goes first."</p>
                {move || {
                    let w = f.warnings();
                    (!w.is_empty()).then(|| view! { <div class="warnstrip">{w.into_iter().map(|t| view! { <p>"⚠ " {t}</p> }).collect_view()}</div> })
                }}
                {move || f.blocked().map(|t| view! { <p class="hint">{t}</p> })}
                <div class="actions">
                    <button type="submit" node_ref=f.save_btn disabled=move || f.saving.get() || f.blocked().is_some() aria-busy=move || f.saving.get().to_string()>
                        {move || if f.saving.get() { "Saving…" } else { "Save" }}
                    </button>
                    <Show when=move || f.dirty.get()>
                        <button type="button" class="quiet" on:click=move |_| f.cancel()>"Cancel"</button>
                    </Show>
                    <Show when=move || f.done.get() != 0>
                        <span class="done" role="status">"✓ Saved."</span>
                    </Show>
                    <Show when=move || !f.failed.with(String::is_empty)>
                        <p class="field-error" role="alert">{f.failed}</p>
                    </Show>
                </div>
            </fieldset>
            <p class="hint footer">{move || if f.has_server.get() {
                "Pictures and the list of what happened always go to the home and the server. This choice is only about the video."
            } else {
                "This home has no server: video stays on the cameras or at home."
            }}</p>
        </form>
    }
}

/// One place: its box, and when ticked, how long (and, for cameras, how much).
#[component]
fn PlaceRow(f: KeepForm, i: usize) -> impl IntoView {
    let (_, label, hint, _) = PLACES[i];
    let draft = f.draft;
    let on = move || draft.with(|d| ticked(d.places, i));
    let (days_id, days_err, gb_err) = (f.id(&format!("days-{i}")), f.id(&format!("days-{i}-err")), f.id("gb-err"));
    view! {
        <div class="place">
            <label class="check">
                <input type="checkbox" id=f.id(&format!("place-{i}")) prop:checked=on aria-describedby=f.id(&format!("place-{i}-hint"))
                    on:change=move |e| draft.update(|d| tick(&mut d.places, i, event_target_checked(&e))) />
                {label}
            </label>
            <p class="hint indent" id=f.id(&format!("place-{i}-hint"))>{hint}</p>
            <Show when=on>
                <div class="limit indent">
                    <label for=days_id.clone()>"Keep for"</label>
                    <input id=days_id.clone() inputmode="numeric" placeholder="no limit" aria-describedby=days_err.clone() aria-invalid=f.invalid(i)
                        prop:value=move || draft.with(|d| d.days[i].clone()) on:input=move |e| draft.update(|d| d.days[i] = event_target_value(&e)) />
                    <span>"days"</span>
                </div>
                {f.error_line(Some(i), days_err.clone())}
                {(i == 0).then(|| view! {
                    <div class="limit indent">
                        <label for=f.id("gb")>"Use at most"</label>
                        <input id=f.id("gb") inputmode="numeric" aria-describedby=gb_err.clone() aria-invalid=f.invalid(3)
                            prop:value=move || draft.with(|d| d.camera_gb.clone()) on:input=move |e| draft.update(|d| d.camera_gb = event_target_value(&e)) />
                        <span>"GB on each camera"</span>
                    </div>
                    {f.error_line(Some(3), gb_err.clone())}
                })}
            </Show>
        </div>
    }
}

/// A camera as an owner action names it: through the server, with its site.
pub(super) fn cam_ref(c: &Client, site: &str, id: &str) -> String {
    if c.is_lan() { id.to_string() } else { format!("{site}/{id}") }
}
