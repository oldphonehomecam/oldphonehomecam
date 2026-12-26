//! The owner's settings: a camera's, and where the home keeps its video.

use leptos::prelude::*;
use leptos::task::spawn_local;
use proto::{Action, Between, Camera, CameraSettings, Keep, Places, Stand};

use super::place::PlaceSetting;
use super::talk::VoiceFields;
use super::{Ctx, HomeCtx, focus_soon, plan_link, reason};
use crate::client::Client;
use crate::util;

pub(super) fn read_only_why() -> &'static str {
    util::or_in_app("Renew plan to change settings.", "This account is read-only for now: settings can't change.")
}

/// Why a camera's settings close: it isn't in this home any more.
pub(super) enum Gone {
    /// its name
    Removed(String),
    /// its name, and the home it is in now
    Moved(String, String),
}

impl Gone {
    /// For a screen reader.
    pub(super) fn said(&self) -> String {
        match self {
            Self::Removed(name) => format!("{name} removed."),
            Self::Moved(name, to) => format!("{name} is in {to} now."),
        }
    }

    /// The notice on the page behind: tone, line 1, line 2.
    pub(super) fn notice(&self) -> (&'static str, String, String) {
        match self {
            Self::Removed(name) => ("ok", format!("{name} was removed."), "To bring it back, approve it again when it asks to join.".into()),
            Self::Moved(name, to) => ("ok", format!("{name} is in {to} now."), "With all its videos. It's back online in a moment.".into()),
        }
    }
}

/// A camera's settings as typed in its form (numbers as text, checked on Save).
#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) struct CamDraft {
    name: String,
    height: u32,
    fps: String,
    pre: String,
    post: String,
    /// between videos: 0 pictures, 1 nothing, 2 low-quality video (set elsewhere; kept)
    between: u8,
    every: String,
    /// its own places, not the home's
    own: bool,
    places: Places,
    retired: bool,
    /// how it stands, if the owner fixed it
    stands: Option<Stand>,
    /// how loud the owner's voice plays on it
    voice: Option<u8>,
    recognise: bool,
}

impl CamDraft {
    fn of(c: &Camera, home: Places) -> Self {
        let s = c.settings;
        let (between, every) = match s.between {
            Between::Pictures { every_s } => (0, every_s),
            Between::Nothing => (1, 60),
            Between::Video { .. } => (2, 60),
        };
        let n = |v: u32| v.to_string();
        Self {
            name: c.name.clone(),
            height: s.max_height,
            fps: n(s.fps),
            pre: n(s.pre_roll_s),
            post: n(s.post_roll_s),
            between,
            every: n(every),
            own: s.keep.is_some(),
            places: s.keep.unwrap_or(home),
            retired: s.retired,
            stands: s.stands,
            voice: s.voice,
            recognise: s.recognise,
        }
    }

    /// The settings to send, or the first thing wrong: (field, error). Fields: 0 name, 1 frames
    /// per second, 2 before, 3 after, 4 picture every, 5 places.
    fn check(&self, stored: CameraSettings, has_server: bool) -> Result<(String, CameraSettings), (u8, &'static str)> {
        let int = |t: &str, lo: u32, hi: u32| t.trim().parse::<u32>().ok().filter(|v| (lo..=hi).contains(v));
        let name = self.name.trim();
        if name.is_empty() {
            return Err((0, "⚠ Give the camera a name."));
        }
        if name.chars().count() > 60 {
            return Err((0, "⚠ Use 60 characters or fewer."));
        }
        let fps = int(&self.fps, 1, 30).ok_or((1, "⚠ Use a whole number from 1 to 30."))?;
        let pre = int(&self.pre, 0, 30).ok_or((2, "⚠ Use a whole number from 0 to 30."))?;
        let post = int(&self.post, 0, 30).ok_or((3, "⚠ Use a whole number from 0 to 30."))?;
        let between = match self.between {
            0 => Between::Pictures { every_s: int(&self.every, 1, 3600).ok_or((4, "⚠ Use a whole number of seconds, from 1 to 3600."))? },
            1 => Between::Nothing,
            _ => stored.between,
        };
        if self.own && !self.places.somewhere(has_server) {
            return Err((5, "⚠ Pick at least one place."));
        }
        let keep = self.own.then_some(self.places);
        Ok((
            name.to_string(),
            CameraSettings {
                between,
                max_height: self.height,
                fps,
                audio: stored.audio,
                pre_roll_s: pre,
                post_roll_s: post,
                keep,
                retired: self.retired,
                stands: self.stands,
                voice: self.voice,
                recognise: self.recognise,
            },
        ))
    }
}

/// The settings form's state, shared by its parts.
#[derive(Clone, Copy)]
struct Form {
    ctx: Ctx,
    home: HomeCtx,
    id: StoredValue<String>,
    cam: Memo<Option<Camera>>,
    /// what is saved, and what is typed
    saved: RwSignal<CamDraft>,
    draft: RwSignal<CamDraft>,
    has_server: Memo<bool>,
    saving: RwSignal<bool>,
    /// the first field that is wrong: (field, error)
    error: RwSignal<Option<(u8, &'static str)>>,
    /// a save that didn't go through
    failed: RwSignal<String>,
    /// "✓ Saved." for a while: its words, and the newest save's number
    done: RwSignal<(String, u32)>,
}

impl Form {
    fn new(ctx: Ctx, home: HomeCtx, cam: Memo<Option<Camera>>) -> Self {
        let id = cam.with_untracked(|c| c.as_ref().map(|c| c.id.clone())).unwrap_or_default();
        let now = move || cam.with(|c| c.as_ref().map(|c| CamDraft::of(c, home.site.with(|s| s.keep.places))));
        let blank = || CamDraft::of(&Camera { id: id.clone(), ..Camera::default() }, Places { camera: false, home: true, server: true });
        let saved = RwSignal::new(untrack(now).unwrap_or_else(blank));
        // edits not saved yet wait here while the page lives
        let draft = RwSignal::new(ctx.drafts.with_untracked(|d| d.get(&id).cloned()).unwrap_or_else(|| saved.get_untracked()));
        // the list says what is saved; edits not saved yet stay
        Effect::new(move |_| {
            if let Some(n) = now()
                && n != saved.get_untracked()
            {
                if draft.get_untracked() == saved.get_untracked() {
                    draft.set(n.clone());
                }
                saved.set(n);
            }
        });
        let f = Self {
            ctx,
            home,
            id: StoredValue::new(id),
            cam,
            saved,
            draft,
            has_server: Memo::new(move |_| home.site.with(|s| s.server)),
            saving: RwSignal::new(false),
            error: RwSignal::new(None),
            failed: RwSignal::new(String::new()),
            done: RwSignal::new((String::new(), 0)),
        };
        Effect::new(move |_| {
            let (d, dirty) = (draft.get(), f.dirty());
            ctx.drafts.update(|m| {
                if dirty {
                    m.insert(f.id.get_value(), d)
                } else {
                    m.remove(&f.id.get_value())
                };
            });
        });
        f
    }

    fn dirty(self) -> bool {
        self.draft.with(|d| self.saved.with(|s| d != s))
    }

    /// Why it can't be saved now, if it can't.
    fn blocked(self) -> Option<&'static str> {
        if self.ctx.is_read_only() {
            return Some(read_only_why());
        }
        self.home.blocked(self.ctx).map(|lost| if lost { "Not connected. You can save when the connection is back." } else { "The home is offline. You can save when it's back." })
    }

    fn edit(self, f: impl FnOnce(&mut CamDraft)) {
        self.draft.update(f);
        self.done.update(|d| d.0.clear());
    }

    fn save(self) {
        let ctx = self.ctx;
        if self.saving.get_untracked() || self.blocked().is_some() {
            return;
        }
        self.failed.set(String::new());
        self.done.update(|d| d.0.clear());
        let stored = self.cam.with_untracked(|c| c.as_ref().map(|c| c.settings)).unwrap_or_default();
        let (new_name, settings) = match self.draft.with_untracked(|d| d.check(stored, self.has_server.get_untracked())) {
            Ok(x) => x,
            Err(e) => {
                self.error.set(Some(e));
                focus_soon(if e.0 == 5 { "#cs-place-0".to_string() } else { format!("#cs-f{}", e.0) });
                return;
            }
        };
        self.error.set(None);
        let Some(c) = ctx.client.get_untracked() else { return };
        let (site, id) = (self.home.site.with_untracked(|s| s.id.clone()), self.id.get_value());
        self.saving.set(true);
        spawn_local(async move {
            match c.act(Action::SetCamera { camera: cam_ref(&c, &site, &id), name: new_name.clone(), settings }).await {
                Ok(()) => {
                    ctx.frame.say("Settings saved.", false);
                    ctx.refresh();
                    // the settings screen may have closed while saving: its form is gone
                    let Some(mut d) = self.draft.try_get_untracked() else { return };
                    d.name.clone_from(&new_name);
                    self.saved.try_set(d.clone());
                    self.draft.try_set(d);
                    let off = self.cam.try_with_untracked(|c| c.as_ref().is_some_and(|c| !c.online)).unwrap_or(false);
                    let text = if off { format!("✓ Saved. {new_name} gets them when it's back online.") } else { "✓ Saved.".into() };
                    let n = self.done.try_update(|d| {
                        d.1 += 1;
                        d.0.clone_from(&text);
                        d.1
                    });
                    util::sleep(if off { 6_000 } else { 4_000 }).await;
                    self.done.try_update(|d| {
                        if Some(d.1) == n {
                            d.0.clear();
                        }
                    });
                }
                Err(e) if e.contains("at least one place") => {
                    self.error.try_set(Some((5, "⚠ Pick at least one place.")));
                }
                Err(e) => {
                    let t = format!("⚠ Couldn't save: {}. Your changes are still here; try again.", reason(&e));
                    ctx.frame.say(t.clone(), true);
                    self.failed.try_set(t);
                }
            }
            self.saving.try_set(false);
            focus_soon("#cs-save");
        });
    }

    fn cancel(self) {
        self.draft.set(self.saved.get_untracked());
        self.error.set(None);
        self.failed.set(String::new());
        self.done.update(|d| d.0.clear());
        focus_soon("#cs-f0");
    }

    /// Field `i`'s error, under it.
    fn err(self, i: u8) -> impl Fn() -> Option<AnyView> + Send + Sync + 'static {
        move || self.error.get().filter(|e| e.0 == i).map(|e| view! { <p class="field-error" id=format!("cs-e{i}")>{e.1}</p> }.into_any())
    }

    fn invalid(self, i: u8) -> impl Fn() -> String + Send + Sync + 'static {
        move || self.error.with(|e| e.is_some_and(|e| e.0 == i)).to_string()
    }

    /// A number field: label, field, unit.
    fn num(self, i: u8, label: &'static str, unit: &'static str, hint: &'static str, get: fn(&CamDraft) -> &String, set: fn(&mut CamDraft, String)) -> impl IntoView {
        view! {
            <div class="cs-num">
                <label for=format!("cs-f{i}")>{label}</label>
                <input id=format!("cs-f{i}") inputmode="numeric" aria-invalid=self.invalid(i) aria-describedby=format!("cs-e{i} {hint}")
                    prop:value=move || self.draft.with(|d| get(d).clone()) on:input=move |e| self.edit(|d| set(d, event_target_value(&e))) />
                <span>{unit}</span>
            </div>
            {self.err(i)}
        }
    }

    fn radio(self, group: &'static str, label: &'static str, on: fn(&CamDraft) -> bool, set: fn(&mut CamDraft)) -> impl IntoView {
        view! {
            <label class="check"><input type="radio" name=group prop:checked=move || self.draft.with(on) on:change=move |_| self.edit(set) />{label}</label>
        }
    }

    /// Place `i`: 0 the camera, 1 home, 2 the server.
    fn place(self, i: usize, label: &'static str) -> impl IntoView {
        let get = move |d: &CamDraft| [d.places.camera, d.places.home, d.places.server][i];
        view! {
            <label class="check"><input type="checkbox" id=format!("cs-place-{i}") aria-describedby="cs-e5" aria-invalid=self.invalid(5) prop:checked=move || self.draft.with(get)
                on:change=move |e| { let on = event_target_checked(&e); self.edit(|d| *[&mut d.places.camera, &mut d.places.home, &mut d.places.server][i] = on) } />{label}</label>
        }
    }
}

/// A camera's settings screen (owner): its form, and removing it. `back_to`: where Back goes, if
/// not to the camera.
#[component]
pub(super) fn CamSettings(home: HomeCtx, cam: Memo<Option<Camera>>, name: Memo<String>, back: Callback<()>, #[prop(optional)] back_to: Option<&'static str>, gone: Callback<Gone>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let f = Form::new(ctx, home, cam);
    let dirty = Memo::new(move |_| f.dirty());
    focus_soon("#cs-title");
    util::window().scroll_to_with_x_and_y(0.0, 0.0);
    let parts = (video_fields(&f), between_fields(&f), where_fields(&f));
    view! {
        <section class="camsettings">
            <button class="quiet back" on:click=move |_| back.run(())>{move || back_to.map_or_else(|| format!("‹ {}", name.get()), |b| format!("‹ {b}"))}</button>
            <h1 id="cs-title" tabindex="-1">{move || format!("{} settings", name.get())}<Show when=move || dirty.get()>" "<span class="badge warn">"Not saved"</span></Show></h1>
            <form class="panel cs-form" novalidate on:submit=move |ev: leptos::ev::SubmitEvent| { ev.prevent_default(); f.save(); }>
                <fieldset class="all" disabled=move || f.saving.get()>
                    <div class="field">
                        <label for="cs-f0">"Name"</label>
                        <input id="cs-f0" maxlength="80" aria-invalid=f.invalid(0) aria-describedby="cs-e0" prop:value=move || f.draft.with(|d| d.name.clone()) on:input=move |e| f.edit(|d| d.name = event_target_value(&e)) />
                        {f.err(0)}
                    </div>
                    {parts}
                    <Show when=move || f.cam.with(|c| c.as_ref().is_some_and(|c| c.talks)) || f.saved.with(|d| d.voice.is_some())>
                        <VoiceFields site=Signal::derive(move || f.home.site.with(|s| s.id.clone())) id=f.id.get_value() volume=Signal::derive(move || f.draft.with(|d| d.voice)) set=Callback::new(move |v| f.edit(|d| d.voice = Some(v))) />
                    </Show>
                    <Show when=move || f.cam.with(|c| c.as_ref().is_some_and(|c| c.recognises)) || f.saved.with(|d| d.recognise)>
                        <label class="check"><input type="checkbox" aria-describedby="cs-h8" prop:checked=move || f.draft.with(|d| d.recognise) on:change=move |e| { let on = event_target_checked(&e); f.edit(|d| d.recognise = on) } />"Recognise what moves"</label>
                        <p class="hint indent" id="cs-h8">"Marks videos with Person, Pet, Bird or Vehicle, and picks better moments for the daily recap. Your home computer looks at each video's picture: it isn't sent anywhere for this. It misses some, mostly in the dark."</p>
                    </Show>
                    <label class="check"><input type="checkbox" aria-describedby="cs-h6" prop:checked=move || f.draft.with(|d| d.retired) on:change=move |e| { let on = event_target_checked(&e); f.edit(|d| d.retired = on) } />"Retired"</label>
                    <p class="hint indent" id="cs-h6">"It stays here with its videos and isn't counted as offline. For a camera you've put away."</p>
                    {move || f.blocked().map(|t| view! { <p class="hint cs-why">{t}</p> })}
                    <div class="actions">
                        <button type="submit" id="cs-save" disabled=move || f.saving.get() || f.blocked().is_some() aria-busy=move || f.saving.get().to_string()>
                            {move || if f.saving.get() { "Saving…" } else { "Save" }}
                        </button>
                        <Show when=move || dirty.get()>
                            <button type="button" class="quiet" on:click=move |_| f.cancel()>"Cancel"</button>
                        </Show>
                        <Show when=move || !f.done.with(|d| d.0.is_empty())>
                            <span class="done" role="status">{move || f.done.with(|d| d.0.clone())}</span>
                        </Show>
                        <Show when=move || !f.failed.with(String::is_empty)>
                            <p class="field-error">{f.failed}</p>
                        </Show>
                    </div>
                </fieldset>
            </form>
            <super::wifi::WifiSetting cam=cam />
            <PlaceSetting home=home cam=cam moved=gone />
            <RemoveCam f=f name=name gone=gone />
        </section>
    }
}

fn video_fields(f: &Form) -> impl IntoView + use<> {
    let f = *f;
    let quality = move || {
        let h = f.draft.with(|d| d.height);
        let odd = ![480, 720, 1080].contains(&h);
        view! {
            {odd.then(|| view! { <option value=h.to_string()>{format!("{h}p (current)")}</option> })}
            <option value="1080">"High (1080p)"</option>
            <option value="720">"Medium (720p)"</option>
            <option value="480">"Low (480p)"</option>
        }
    };
    view! {
        <fieldset>
            <legend>"Video"</legend>
            <p class="hint">"This camera records a video only when something moves."</p>
            <div class="cs-num">
                <label for="cs-q">"Quality"</label>
                <select id="cs-q" prop:value=move || f.draft.with(|d| d.height.to_string()) on:change=move |e| { let h = event_target_value(&e).parse().unwrap_or(1080); f.edit(|d| d.height = h) }>{quality}</select>
            </div>
            {f.num(1, "Frames per second", "", "cs-h1", |d| &d.fps, |d, v| d.fps = v)}
            <p class="hint" id="cs-h1">"1 to 30. Fewer frames use less space."</p>
            <div class="cs-num">
                <label for="cs-turn">"Picture"</label>
                <select id="cs-turn" aria-describedby="cs-h5" prop:value=move || f.draft.with(|d| stand_value(d.stands)) on:change=move |e| { let s = stand_of(&event_target_value(&e)); f.edit(|d| d.stands = s) }>
                    <option value="auto">"Turns with the camera"</option>
                    <option value="up">"Fixed: standing up"</option>
                    <option value="left">"Fixed: on its left side"</option>
                    <option value="right">"Fixed: on its right side"</option>
                    <option value="down">"Fixed: upside down"</option>
                </select>
            </div>
            <p class="hint" id="cs-h5">"Fix it if the video comes out turned, as for a phone lying flat. Seen from behind the camera. A browser camera turns with its screen."</p>
            {f.num(2, "Keep before movement", "seconds", "cs-h2", |d| &d.pre, |d, v| d.pre = v)}
            {f.num(3, "Keep after movement", "seconds", "cs-h2", |d| &d.post, |d, v| d.post = v)}
            <p class="hint" id="cs-h2">"Up to 30 seconds each."</p>
        </fieldset>
    }
}

fn stand_value(s: Option<Stand>) -> String {
    match s {
        None => "auto",
        Some(Stand::Up) => "up",
        Some(Stand::Left) => "left",
        Some(Stand::Right) => "right",
        Some(Stand::Down) => "down",
    }
    .into()
}

fn stand_of(v: &str) -> Option<Stand> {
    match v {
        "up" => Some(Stand::Up),
        "left" => Some(Stand::Left),
        "right" => Some(Stand::Right),
        "down" => Some(Stand::Down),
        _ => None,
    }
}

fn between_fields(f: &Form) -> impl IntoView + use<> {
    let f = *f;
    view! {
        <fieldset aria-describedby="cs-e4">
            <legend>"Between videos"</legend>
            <div class="check">
                {f.radio("between", "A picture every", |d| d.between == 0, |d| d.between = 0)}
                <input id="cs-f4" class="every" inputmode="numeric" aria-label="Seconds between pictures" aria-describedby="cs-e4" aria-invalid=f.invalid(4) disabled=move || f.draft.with(|d| d.between != 0)
                    prop:value=move || f.draft.with(|d| d.every.clone()) on:input=move |e| f.edit(|d| d.every = event_target_value(&e)) />
                <span>"seconds"</span>
            </div>
            {f.err(4)}
            {f.radio("between", "Nothing", |d| d.between == 1, |d| d.between = 1)}
            <Show when=move || f.saved.with(|d| d.between == 2)>
                {f.radio("between", "Low-quality video", |d| d.between == 2, |d| d.between = 2)}
                <p class="hint indent">"Set up outside this page. Pick another choice to replace it."</p>
            </Show>
        </fieldset>
    }
}

fn where_fields(f: &Form) -> impl IntoView + use<> {
    let f = *f;
    let home_places = move || f.home.site.with(|s| s.keep.places);
    let hosted_only = move || f.home.is_hosted_only(f.ctx);
    let cloud = move || !f.ctx.lan.get();
    view! {
        <fieldset aria-describedby="cs-e5">
            <legend>"Where to keep its video"</legend>
            {f.radio("where", "Same as the home", |d| !d.own, |d| d.own = false)}
            <p class="hint indent">{move || format!("Now: {}.", places_words(home_places(), f.has_server.get(), hosted_only(), cloud()))}</p>
            {f.radio("where", "Choose for this camera", |d| d.own, |d| d.own = true)}
            <Show when=move || f.draft.with(|d| d.own)>
                <div class="indent">
                    {f.place(0, "On this camera")}
                    {move || (!hosted_only()).then(|| f.place(1, "At home"))}
                    {move || f.has_server.get().then(|| f.place(2, if cloud() { "In the cloud" } else { "On the server" }))}
                </div>
            </Show>
            {f.err(5)}
        </fieldset>
    }
}

/// Where a camera can be removed: a button, then its confirm.
#[component]
fn RemoveCam(f: Form, name: Memo<String>, gone: Callback<Gone>) -> impl IntoView {
    let ctx = f.ctx;
    // idle, asking, removing
    let stage = RwSignal::new(0u8);
    let rm_err = RwSignal::new(String::new());
    let remove = move |_| {
        let Some(c) = ctx.client.get_untracked() else { return };
        let (site, id, n) = (f.home.site.with_untracked(|s| s.id.clone()), f.id.get_value(), name.get_untracked());
        stage.set(2);
        rm_err.set(String::new());
        spawn_local(async move {
            match c.act(Action::RemoveCamera { camera: cam_ref(&c, &site, &id) }).await {
                Ok(()) => {
                    ctx.drafts.update(|d| {
                        d.remove(&id);
                    });
                    gone.run(Gone::Removed(n));
                }
                Err(e) => {
                    stage.try_set(1);
                    rm_err.try_set(format!("⚠ Couldn't remove: {}. Try again.", reason(&e)));
                    focus_soon("#cs-cancel");
                }
            }
        });
    };
    let ask = move |_| {
        stage.set(1);
        focus_soon("#cs-cancel");
    };
    let no = move || {
        stage.set(0);
        rm_err.set(String::new());
        focus_soon("#cs-remove");
    };
    let keys = move |e: leptos::ev::KeyboardEvent| {
        if e.key() == "Escape" && stage.get_untracked() == 1 {
            no();
        }
    };
    let blocked = move || f.blocked().map(|t| t.replace("save", "remove"));
    view! {
        <h2>"Remove this camera"</h2>
        <div class="panel cs-remove" on:keydown=keys>
            <p>"It stops recording here, and its videos can't be opened from here any more. To keep them in view, mark it Retired instead."</p>
            {move || (!rm_err.with(String::is_empty)).then(|| view! { <p class="field-error">{rm_err}</p> })}
            {move || blocked().map(|t| view! { <p class="hint">{t}</p> })}
            {move || if stage.get() == 0 {
                view! { <div class="actions"><button class="danger-secondary" id="cs-remove" disabled=move || blocked().is_some() on:click=ask>"Remove camera"</button></div> }.into_any()
            } else {
                let busy = move || stage.get() == 2;
                view! {
                    <p class="ask">{move || format!("Remove {}? Its videos can't be opened from here after this. To come back, it has to be approved again.", name.get())}</p>
                    <div class="actions">
                        <button class="danger" disabled=move || busy() || blocked().is_some() aria-busy=move || busy().to_string() on:click=remove>{move || if busy() { "Removing…" } else { "Remove" }}</button>
                        <button class="quiet" id="cs-cancel" disabled=busy on:click=move |_| no()>"Cancel"</button>
                    </div>
                }
                .into_any()
            }}
        </div>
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

const CLOUD_PLACE: (&str, &str, &str, &str) = ("Cloud", "In the cloud", "Saved automatically in your cloud storage.", "in the cloud");

const fn place_copy(i: usize, cloud: bool) -> (&'static str, &'static str, &'static str, &'static str) {
    if i == 2 && cloud { CLOUD_PLACE } else { PLACES[i] }
}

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

/// "at home and in the cloud" (places in their order).
fn places_words(p: Places, has_server: bool, hosted_only: bool, cloud: bool) -> String {
    let server_word = if cloud { "in the cloud" } else { "on the server" };
    let w: Vec<&str> = [(p.camera, "on each camera"), (p.home && !hosted_only, "at home"), (p.server && has_server, server_word)].into_iter().filter(|x| x.0).map(|x| x.1).collect();
    match w.as_slice() {
        [] => "nowhere".to_string(),
        [one] => (*one).to_string(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// "At home and in the cloud"
fn places_line(p: Places, has_server: bool, hosted_only: bool, cloud: bool) -> String {
    let s = places_words(p, has_server, hosted_only, cloud);
    let mut c = s.chars();
    c.next().map_or_default(|f| f.to_uppercase().chain(c).collect())
}

/// "Home: until space runs low · Cloud: 30 days"
fn limits_line(k: &Keep, has_server: bool, hosted_only: bool, cloud: bool) -> String {
    let days = [k.camera_days, k.home_days, k.server_days];
    (0..3)
        .filter(|&i| ticked(k.places, i) && (i != 1 || !hosted_only) && (i < 2 || has_server))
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
                _ => format!("{}: {d}", place_copy(i, cloud).0),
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
    hosted_only: Memo<bool>,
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
        let dirty = Memo::new(move |_| draft.with(|d| *d != Draft::of(&saved.get())));
        // Track dirty state in the shared Frame for the Unsaved-Changes Guard
        let counted = StoredValue::new(false);
        Effect::new(move |_| {
            let is_dirty = dirty.get();
            let was = counted.get_value();
            if is_dirty && !was {
                counted.set_value(true);
                ctx.frame.dirty_count.update(|n| *n = n.saturating_add(1));
            } else if !is_dirty && was {
                counted.set_value(false);
                ctx.frame.dirty_count.update(|n| *n = n.saturating_sub(1));
            }
        });
        on_cleanup(move || {
            if counted.get_value() {
                counted.set_value(false);
                ctx.frame.dirty_count.try_update(|n| *n = n.saturating_sub(1));
            }
        });
        Self {
            ctx,
            home,
            has_server: Memo::new(move |_| site.with(|s| s.server)),
            hosted_only: Memo::new(move |_| home.is_hosted_only(ctx)),
            saved,
            draft,
            dirty,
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

    /// The place is offered here (the home computer is omitted on hosted-only Cloud homes;
    /// the server/cloud is only offered when the home has one).
    fn offered(self, i: usize) -> bool {
        match i {
            0 => true,
            1 => !self.hosted_only.get(),
            _ => self.has_server.get(),
        }
    }

    /// Limits stricter than saved: saving deletes video.
    fn warnings(self) -> Vec<String> {
        let (d, k) = (self.draft.get(), self.saved.get());
        let cloud = !self.ctx.lan.get();
        let old = [k.camera_days, k.home_days, k.server_days];
        let mut v: Vec<String> = (0..3)
            .filter(|&i| ticked(d.places, i) && self.offered(i))
            .filter_map(|i| parse_days(&d.days[i]).filter(|&n| n > 0 && (old[i] == 0 || n < old[i])).map(|n| (i, n)))
            .map(|(i, n)| format!("Saving deletes video older than {n} {} {}.", if n == 1 { "day" } else { "days" }, place_copy(i, cloud).3))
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

    /// Inline warning when entered Cloud days exceed the user's plan retention cap.
    fn plan_cap_warning(self) -> Option<String> {
        if self.ctx.lan.get() {
            return None;
        }
        let acc = self.ctx.account.get();
        if acc.retention_days == 0 {
            return None;
        }
        let d = self.draft.get();
        if !d.places.server {
            return None;
        }
        let entered = parse_days(&d.days[2]).unwrap_or(0);
        if entered > acc.retention_days {
            Some(format!("Your {} plan keeps cloud video for up to {} days. Longer limits won't keep video past {} days.", acc.plan_title(), acc.retention_days, acc.retention_days))
        } else {
            None
        }
    }

    /// Why saving can't be done now.
    fn blocked(self) -> Option<&'static str> {
        if self.ctx.is_read_only() {
            return Some(read_only_why());
        }
        self.home.blocked(self.ctx).map(|lost| if lost { "Not connected. You can save when the connection is back." } else { "The home is offline. You can save when it's back." })
    }

    /// The form as a setting to save, or the first thing wrong with it.
    fn check(self) -> Result<Keep, (Option<usize>, &'static str)> {
        let (mut d, k) = (self.draft.get_untracked(), self.saved.get_untracked());
        let has_server = self.has_server.get_untracked();
        if self.hosted_only.get_untracked() {
            d.places.home = false;
        }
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
    let ctx = expect_context::<Ctx>();
    let f = KeepForm::new(ctx, home);
    let open = RwSignal::new(false);
    let plan_note = move || {
        if ctx.lan.get() {
            return String::new();
        }
        let acc = ctx.account.get();
        if acc.retention_days > 0 { format!(" (Your {} plan keeps up to {} days)", acc.plan_title(), acc.retention_days) } else { String::new() }
    };
    view! {
        <div class="fold">
            <button class="bare fold-head" aria-expanded=move || open.get().to_string() aria-controls=f.id("form") on:click=move |_| open.update(|o| *o = !*o)>
                <span class="text">
                    <span class="title">"Video kept" <Show when=move || f.dirty.get()>" "<span class="badge warn">"Not saved"</span></Show></span>
                    <span class="l1">{move || places_line(f.saved.get().places, f.has_server.get(), f.hosted_only.get(), !ctx.lan.get())}</span>
                    <span class="sub">{move || format!("{}{}", limits_line(&f.saved.get(), f.has_server.get(), f.hosted_only.get(), !ctx.lan.get()), plan_note())}</span>
                </span>
                <span class="fold-hint">{move || if open.get() { "Hide ▴" } else { "Change ▾" }}</span>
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
    let plan_cap_line = move || {
        if f.ctx.lan.get() {
            return None;
        }
        let acc = f.ctx.account.get();
        if acc.retention_days == 0 {
            return None;
        }
        let gb_total = acc.storage_bytes / (1 << 30);
        Some(format!("Your {} plan keeps cloud video for up to {} days ({gb_total} GB total).", acc.plan_title(), acc.retention_days))
    };
    view! {
        <form class="keep-form" id=f.id("form") novalidate on:submit=save>
            <fieldset class="all" disabled=move || f.saving.get() || f.ctx.is_read_only()>
                <fieldset aria-describedby=format!("{} {}", f.id("where-hint"), f.id("where-err"))>
                    <legend>"Where to keep video"</legend>
                    <p class="hint" id=f.id("where-hint")>"A camera can choose its own places in its settings."</p>
                    <PlaceRow f=f i=0 />
                    {move || (!f.hosted_only.get()).then(|| view! { <PlaceRow f=f i=1 /> })}
                    {move || f.has_server.get().then(|| view! { <PlaceRow f=f i=2 /> })}
                    {f.error_line(None, f.id("where-err"))}
                </fieldset>
                <p class="hint">"Leave days empty to keep video until space runs low; then the oldest goes first."</p>
                {move || plan_cap_line().map(|line| view! { <p class="hint">{line}</p> })}
                {move || f.plan_cap_warning().map(|msg| view! {
                    <div class="warnstrip">
                        <p>"⚠ " {msg} " "{plan_link("See plans", "")}</p>
                    </div>
                })}
                {move || {
                    let w = f.warnings();
                    (!w.is_empty()).then(|| view! { <div class="warnstrip">{w.into_iter().map(|t| view! { <p>"⚠ " {t}</p> }).collect_view()}</div> })
                }}
                {move || f.blocked().map(|t| view! {
                    <p class="hint">{t}{f.ctx.is_read_only().then(|| view! { " "{plan_link("Renew plan", "")} })}</p>
                })}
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
            <p class="hint footer">{move || if f.hosted_only.get() {
                "Pictures and the list of what happened are saved in your cloud storage. This choice is only about the video."
            } else if f.has_server.get() {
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
    let cloud = !f.ctx.lan.get_untracked();
    let (_, label, hint, _) = place_copy(i, cloud);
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
