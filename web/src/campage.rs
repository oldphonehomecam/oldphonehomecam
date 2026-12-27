//! The camera page (`/camera`): name this device, start it as one of the home's cameras, and see from
//! across the room whether it is on. One band says what the camera does (on, recording, not recording:
//! three shapes, three words); its second line says what's in the way. The recording itself is
//! [`crate::camera`].

use leptos::prelude::*;
use leptos::task::spawn_local;
use proto::Between;

use crate::camera::{self, Conn, NoCamera, Status, Why};
use crate::start::{at_home, follow_answers, secure_page, set_title};
use crate::util::cap;
use crate::watch::login::LoginForm;
use crate::watch::{focus_soon, icon};
use crate::{Found, Frame, util};

/// What the preview shows.
#[derive(Clone, PartialEq, Eq, Debug)]
enum Preview {
    Opening,
    Showing,
    No(NoCamera),
}

/// Why the camera is off, said in the band.
#[derive(Clone, PartialEq, Eq, Debug)]
enum OffNote {
    /// the person stopped it
    Stopped,
    /// it stopped by itself
    Failed(Why),
    /// the cloud doesn't take it: it was removed (`was`), or never in
    NotIn { was: bool },
}

/// What the camera does, for the band.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Does {
    On,
    Recording,
    Nothing,
}

/// The longest camera name (as the camera's settings).
const MAX_NAME: usize = 60;

/// Names to tap: where cameras mostly stand.
const NAMES: [&str; 5] = ["Front door", "Kitchen", "Living room", "Bedroom", "Garden"];

/// Saved while this browser's camera is on: a page that finds it set turns the camera back on.
const ON: &str = "hc_on";

/// This tab's camera is on, and where its page is: another page that finds it knows it was left.
const LEFT: &str = "hc_left_camera";

thread_local! {
    /// this page's camera is on, for the top bar: its name leads away, which would stop it
    static RUNS: ArcRwSignal<bool> = ArcRwSignal::new(false);
}

/// Is this page's camera on?
pub fn is_on() -> bool {
    RUNS.with(Clone::clone).get()
}

fn session() -> Option<web_sys::Storage> {
    util::window().session_storage().ok().flatten()
}

/// The page was left with its camera on, which stopped it: its address, once.
pub(crate) fn left() -> Option<String> {
    let s = session()?;
    let url = s.get_item(LEFT).ok().flatten()?;
    let _ = s.remove_item(LEFT);
    url.starts_with("/camera").then_some(url)
}

fn mb(b: u64) -> String {
    format!("{:.1} MB", b as f64 / 1e6)
}

/// "It keeps a video when something moves, and a picture every minute.": as the owner set it.
fn keeps(b: Between) -> String {
    let and = match b {
        Between::Nothing => String::new(),
        Between::Pictures { every_s: 60 } => ", and a picture every minute".into(),
        Between::Pictures { every_s } if every_s > 0 && every_s % 60 == 0 => format!(", and a picture every {} minutes", every_s / 60),
        Between::Pictures { every_s } => format!(", and a picture every {every_s} seconds"),
        Between::Video { .. } => ", and a small one all the time".into(),
    };
    format!("It keeps a video when something moves{and}.")
}

/// "Battery 80%, charging", "Battery 15%", plus "hot".
fn power_words(p: proto::Power) -> String {
    let mut v = vec![];
    match (p.battery, p.charging) {
        (Some(b), Some(true)) => v.push(format!("Battery {b}%, charging")),
        (Some(b), _) => v.push(format!("Battery {b}%")),
        (None, Some(true)) => v.push("Charging".into()),
        (None, Some(false)) => v.push("On battery".into()),
        (None, None) => {}
    }
    if p.hot {
        v.push("hot".into());
    }
    if p.saver {
        v.push("lower quality to save power".into());
    }
    cap(&v.join(", "))
}

/// The page's state; copied into every closure.
#[derive(Clone, Copy)]
struct Cam {
    frame: Frame,
    /// the home this device is in, once known and allowed
    home: Memo<Option<Found>>,
    /// that home, as people call it
    home_name: Memo<String>,
    /// the home's own computer serves the page, not the cloud
    lan: Memo<bool>,
    /// the search for the home is over
    searched: ReadSignal<bool>,
    signed_in: ReadSignal<bool>,
    status: Status,
    video: NodeRef<leptos::html::Video>,
    /// the running camera; dropping it stops the camera
    running: StoredValue<Option<camera::Running>, LocalStorage>,
    /// the preview's stream before the camera starts (starting hands it over)
    stream: StoredValue<Option<web_sys::MediaStream>, LocalStorage>,
    name: RwSignal<String>,
    name_err: RwSignal<Option<&'static str>>,
    start_err: RwSignal<Option<String>>,
    preview: RwSignal<Preview>,
    /// the camera takes over a second to open
    slow: RwSignal<bool>,
    /// it hasn't opened in 10 s: say so, and offer to try again
    stuck: RwSignal<bool>,
    /// which ask for the camera is the latest: an older one that answers late gives its camera back
    asks: StoredValue<u32>,
    /// this page load has tried to turn the camera back on (`ON`)
    resumed: StoredValue<bool>,
    /// started by a person: asking to join is expected, and it waits for the owner
    asked: StoredValue<bool>,
    lens: RwSignal<String>,
    lenses: RwSignal<usize>,
    on: RwSignal<bool>,
    starting: RwSignal<bool>,
    off_note: RwSignal<Option<OffNote>>,
    details: RwSignal<bool>,
    /// "Log in and add it" was pressed: the login shows, and after it the camera starts
    joining: RwSignal<bool>,
}

impl Cam {
    fn blocked(self) -> bool {
        matches!(self.preview.get(), Preview::No(_))
    }

    /// Open the camera for the preview (again).
    fn show(self) {
        let facing = self.lens.get_untracked();
        self.preview.set(Preview::Opening);
        self.slow.set(false);
        self.stuck.set(false);
        let ask = self.asks.get_value().wrapping_add(1);
        self.asks.set_value(ask);
        let still = move || self.asks.try_get_value() == Some(ask) && self.preview.try_get_untracked() == Some(Preview::Opening);
        set_timeout(move || self.slow.set(still()), std::time::Duration::from_secs(1));
        set_timeout(move || self.stuck.set(still()), std::time::Duration::from_secs(10));
        if !secure_page() {
            self.preview.set(Preview::No(NoCamera::Insecure));
            return;
        }
        spawn_local(async move {
            if let Some(old) = self.stream.get_value() {
                camera::close(&old);
            }
            let opened = camera::open(&facing).await;
            if self.asks.try_get_value() != Some(ask) {
                // a later ask took over (or the page is gone)
                if let Ok(s) = &opened {
                    camera::close(s);
                }
                return;
            }
            match opened {
                Ok(s) => {
                    if let Some(v) = self.video.get_untracked() {
                        v.set_src_object(Some(&s));
                    }
                    self.stream.set_value(Some(s));
                    self.preview.set(Preview::Showing);
                    self.lenses.set(camera::camera_count().await);
                }
                Err(e) => self.preview.set(Preview::No(e)),
            }
        });
    }

    /// The camera was on when this page went away (a reload, the browser closed or crashed), not
    /// turned off here: turn it on again, once, so it doesn't stay off unnoticed, and the videos it
    /// held go out.
    fn resume(self) {
        if self.resumed.get_value() || self.on.get_untracked() || self.starting.get_untracked() || util::local_get(ON).as_deref() != Some("1") {
            return;
        }
        self.resumed.set_value(true);
        self.start(false);
    }

    /// On or off, for this page, the top bar and the page this one is left for.
    fn turned(self, on: bool) {
        self.on.set(on);
        RUNS.with(Clone::clone).set(on);
        if let Some(s) = session() {
            let _ = match self.home.get_untracked().filter(|_| on) {
                Some(h) => s.set_item(LEFT, &format!("/camera?site={}", h.id)),
                None => s.remove_item(LEFT),
            };
        }
    }

    fn switch(self) {
        let other = if self.lens.get_untracked() == "user" { "environment" } else { "user" };
        util::local_set("hc_facing", other);
        self.lens.set(other.into());
        self.show();
    }

    /// "Start camera": check the name, then start. `by_person`: pressed, not turned back on.
    fn start(self, by_person: bool) {
        let (Some(site), Some(video)) = (self.home.get_untracked(), self.video.get_untracked()) else { return };
        if self.starting.get_untracked() {
            return;
        }
        let n = self.name.get_untracked().trim().to_string();
        self.start_err.set(None);
        if n.is_empty() || n.chars().count() > MAX_NAME {
            self.name_err.set(Some(if n.is_empty() { "⚠ Give this camera a name." } else { "⚠ Use at most 60 characters." }));
            focus_soon("#cam-name");
            return;
        }
        self.name_err.set(None);
        util::local_set("hc_camera_name", &n);
        // turning it back on is for a fresh page only, not after it stops here
        self.resumed.set_value(true);
        self.asked.set_value(by_person);
        self.starting.set(true);
        self.status.reset();
        spawn_local(async move {
            let opened = match self.stream.get_value() {
                Some(st) => Ok(st),
                None => camera::open(&self.lens.get_untracked()).await,
            };
            self.stream.set_value(None);
            match opened {
                Ok(st) => match camera::start(site.id, n, video, st, self.status, by_person).await {
                    Ok(r) => {
                        util::local_set(ON, "1");
                        // the page was left meanwhile
                        if self.running.try_set_value(Some(r)).is_some() {
                            return;
                        }
                        self.off_note.set(None);
                        self.turned(true);
                        self.frame.say("Camera on.", false);
                        focus_soon("#cam-h1");
                    }
                    Err(e) => {
                        self.start_err.set(Some(if e == camera::OTHER_TAB {
                            "⚠ This browser already runs a camera in another tab. Use that tab, or close it and start again.".into()
                        } else {
                            format!("⚠ Couldn't start the camera: {e}. Try again.")
                        }));
                        self.show();
                    }
                },
                Err(e) => self.preview.set(Preview::No(e)),
            }
            self.starting.set(false);
        });
    }

    /// The camera is off: let go of it, say why, and show the preview again.
    fn let_go(self, note: OffNote) {
        self.running.set_value(None);
        self.turned(false);
        self.status.reset();
        self.off_note.set(Some(note));
        self.details.set(false);
        self.show();
        focus_soon("#cam-start");
    }

    fn stop(self) {
        util::local_set(ON, "");
        self.let_go(OffNote::Stopped);
        self.frame.say("Camera off.", false);
    }

    /// What the camera does. One that can't keep its videos isn't recording, whatever moves.
    fn does(self) -> Does {
        if !self.on.get() || self.status.storage.get().is_some() {
            Does::Nothing
        } else if self.status.recording.get() {
            Does::Recording
        } else {
            Does::On
        }
    }

    /// The band's second line, and whether it says what's in the way.
    fn second(self) -> (bool, String) {
        let s = self.status;
        let home = self.home_name.get();
        if let Some(note) = self.off_note.get().filter(|_| !self.on.get()) {
            let line = match note {
                OffNote::Stopped => "You stopped it. Nothing is filmed now.".to_string(),
                OffNote::Failed(Why::Gone) => "The camera was unplugged, or another app took it. Start it again below.".into(),
                OffNote::Failed(Why::NoVideo) => "The camera gave no video for 15 seconds: the screen was locked, or another app uses it. Start it again below.".into(),
                OffNote::Failed(Why::Replaced) => "It was started again somewhere else. Starting it here stops it there.".into(),
                OffNote::Failed(Why::Removed) => format!("Not in {home} any more: the owner removed it. Started again, it asks to join."),
                OffNote::Failed(Why::Encoder(e)) => format!("This browser couldn't make the video ({e}). Try again, or use another browser."),
                OffNote::NotIn { was: true } => format!("Not in {home} any more. Nobody sees its videos."),
                OffNote::NotIn { was: false } => format!("Not in {home}. Nobody sees its videos."),
            };
            return (false, line);
        }
        if let Some(e) = s.storage.get() {
            let full = e.to_lowercase().contains("quota") || e.to_lowercase().contains("space");
            return (true, if full { "This device is full. Make some room on it: it goes on by itself.".into() } else { format!("It can't save videos on this device ({e}). It goes on trying.") });
        }
        let to = if self.lan.get() { "the home" } else { "the cloud" };
        let away = matches!(s.conn.get(), Conn::Away);
        if s.full() {
            return (true, format!("{}No room left here. The oldest videos that wait are being deleted.", if away { format!("It can't reach {to}. ") } else { String::new() }));
        }
        match s.conn.get() {
            Conn::Waiting => (true, "One step left: on your own phone, open Old Phone Home Cam and tap “Add it”. It records here until then.".into()),
            Conn::Away => (true, format!("It can't reach {to}. It keeps the videos here and sends them later.")),
            Conn::Refused(e) if e.contains("out of date") => (true, "This page is out of date. Load it again. It keeps the videos here until then.".into()),
            Conn::Refused(e) if e.contains("home network") => (true, "This device isn't on the home Wi-Fi. It keeps the videos here and sends them later.".into()),
            Conn::Refused(e) => (true, format!("{} doesn't take its videos ({}). It keeps them here and tries again.", cap(to), e.trim_end_matches('.'))),
            _ if s.recording.get() => (false, "Something is moving.".into()),
            Conn::Looking | Conn::Off => (false, "Connecting…".into()),
            Conn::In(_) => (false, keeps(s.between.get())),
        }
    }

    /// What the camera does, to be read from across the room.
    fn band(self) -> impl IntoView {
        let does = Memo::new(move |_| self.does());
        let second = Memo::new(move |_| self.second());
        let action = move || match (self.off_note.get().filter(|_| !self.on.get()), self.status.conn.get()) {
            (Some(OffNote::NotIn { .. }), _) if self.signed_in.get() => Some(view! { <button on:click=move |_| self.start(true)>"Add it again"</button> }.into_any()),
            (Some(OffNote::NotIn { .. }), _) => Some(
                view! {
                    <Show when=move || !self.joining.get()>
                        <button on:click=move |_| { self.joining.set(true); focus_soon("#owner-pw"); }>"Log in and add it"</button>
                    </Show>
                }
                .into_any(),
            ),
            // it comes back on by itself
            (_, Conn::Refused(e)) if e.contains("out of date") => Some(view! { <button on:click=|_| { let _ = util::window().location().reload(); }>"Load it again"</button> }.into_any()),
            _ => None,
        };
        view! {
            <Show when=move || self.on.get() || self.off_note.with(Option::is_some)>
                <section class="band" class:rec=move || does.get() == Does::Recording class:not=move || does.get() == Does::Nothing aria-label="What the camera does">
                    {move || match does.get() {
                        Does::Nothing => icon::offline().into_any(),
                        _ => view! { <svg class="eye" viewBox="0 0 52 52" aria-hidden="true"><circle class="ball" cx="26" cy="26" r="26" /><circle class="iris" cx="26" cy="26" r="14" /><circle class="glint" cx="34" cy="17" r="6" /></svg> }.into_any(),
                    }}
                    <div role="status">
                        <p class="big">{move || match does.get() { Does::On => "Camera on", Does::Recording => "Recording", Does::Nothing => "Not recording" }}</p>
                        <p class="why">{move || second.with(|s| s.0).then(icon::todo)}<span>{move || second.with(|s| s.1.clone())}</span></p>
                    </div>
                    {action}
                </section>
            </Show>
        }
    }

    /// Who is there, and who could be.
    fn who(self) -> impl IntoView {
        let s = self.status;
        let there = move || match (s.speaking.get(), s.live.get()) {
            (true, _) => "Someone is speaking to you through this device.",
            (_, true) => "Someone is watching live.",
            _ => "",
        };
        view! {
            <div class="who">
                <p class="there" role="status">{there}</p>
                <Show when=move || s.needs_tap.get()>
                    <p class="tap"><span>"Someone spoke to you, but this page can't make a sound before it's tapped."</span>
                        <button class="secondary" on:click=move |_| s.needs_tap.set(false)>"Let it speak"</button></p>
                </Show>
                <p>{move || if self.lan.get() { "Anyone on this Wi-Fi can watch. From outside, nobody without the password." } else { "Only people with the password can watch." }}</p>
            </div>
        }
    }

    /// The camera's picture, or why there's none.
    fn stage(self) -> impl IntoView {
        let msg = move || {
            let (t, l) = match self.preview.get() {
                Preview::Opening if self.stuck.get() => ("The camera hasn't opened", "If you chose Allow, try again.".to_string()),
                Preview::Opening if self.slow.get() => ("Opening the camera…", "If your browser asks to use the camera, choose Allow.".to_string()),
                Preview::Opening | Preview::Showing => return None,
                Preview::No(NoCamera::Blocked) => ("Can't use the camera", "Allow the camera for this page in your browser's settings, then try again.".to_string()),
                Preview::No(NoCamera::Missing) => ("No camera found", "This device has no camera this browser can use.".to_string()),
                Preview::No(NoCamera::Busy) => ("The camera is busy", "Another app is using it. Close that app, then try again.".to_string()),
                Preview::No(NoCamera::Other(e)) => ("Can't use the camera", format!("{e}.")),
                Preview::No(NoCamera::Insecure) => ("This address can't use the camera", "Browsers allow the camera only on a secure address.".to_string()),
            };
            let insecure = self.preview.get() == Preview::No(NoCamera::Insecure);
            let secure = insecure.then(|| self.home.get().and_then(|f| crate::start::camera_href(&f))).flatten();
            let again = (self.blocked() && !insecure) || (self.stuck.get() && self.preview.get() == Preview::Opening);
            Some(view! {
                <div class="msg" id="cam-msg">
                    <span class="t">{t}</span>
                    <span>{l}</span>
                    {again.then(|| view! { <button class="onpic" on:click=move |_| self.show()>"Try again"</button> })}
                    {match secure {
                        Some(h) => Some(view! { <a class="button onpic" href=h>"Open the secure address"</a> }.into_any()),
                        None if insecure => Some(view! { <span>"This home has none yet. Its owner can turn it on."</span> }.into_any()),
                        None => None,
                    }}
                </div>
            })
        };
        view! {
            <div class="stage cam-stage">
                <video node_ref=self.video class:mirror=move || self.lens.get() == "user" autoplay muted playsinline aria-label="What the camera sees"></video>
                <div class="dim" class:on=move || self.blocked() || (self.slow.get() && self.preview.get() == Preview::Opening)></div>
                {msg}
                <Show when=move || { self.lenses.get() > 1 && !self.on.get() && self.preview.get() == Preview::Showing }>
                    <button class="onpic lens" on:click=move |_| self.switch()>
                        {move || if self.lens.get() == "user" { "Switch to back camera" } else { "Switch to front camera" }}
                    </button>
                </Show>
            </div>
        }
    }

    /// Off: the name, and what helps.
    fn off_view(self) -> impl IntoView {
        view! {
            <form id="cam-form" novalidate on:submit=move |e: leptos::ev::SubmitEvent| { e.prevent_default(); self.start(true) }>
                <div class="field">
                    <label for="cam-name">"Name"</label>
                    <p class="hint" id="cam-name-hint">"Where it stands. Everyone who watches sees it."</p>
                    <input id="cam-name" maxlength="60" autocomplete="off" enterkeyhint="done" aria-describedby="cam-name-hint cam-name-err" aria-invalid=move || self.name_err.get().is_some().to_string()
                        prop:value=move || self.name.get() on:input=move |e| { self.name.set(event_target_value(&e)); self.name_err.set(None); } />
                    <p class="field-error" id="cam-name-err" role="alert">{move || self.name_err.get()}</p>
                </div>
                <div class="names" role="group" aria-label="Names to tap">
                    {NAMES.map(|n| view! {
                        <button type="button" class="chip" aria-pressed=move || self.name.with(|x| x.trim() == n).to_string() on:click=move |_| { self.name.set(n.into()); self.name_err.set(None); }>{n}</button>
                    }).collect_view()}
                </div>
            </form>
            <p>"Plug it in, and keep this page open and in front. Locking the screen or leaving the page stops the camera."</p>
            <p><b>"People here will be filmed. Tell them."</b></p>
        }
    }

    /// The one button, always in view: "Start camera" or "Stop camera".
    fn bar(self) -> impl IntoView {
        view! {
            <div class="cam-bar">
                <Show when=move || self.on.get() fallback=move || view! {
                    <p class="field-error" role="alert">{move || self.start_err.get()}</p>
                    <button type="submit" form="cam-form" id="cam-start" disabled=move || self.blocked() || self.starting.get() aria-busy=move || self.starting.get().to_string()
                        aria-describedby=move || if self.blocked() { "cam-msg" } else { "" }>
                        {move || if self.starting.get() { "Starting…" } else { "Start camera" }}
                    </button>
                }>
                    <button id="cam-stop" class="secondary" on:click=move |_| self.stop()>"Stop camera"</button>
                </Show>
            </div>
        }
    }

    /// On: battery or heat, when there's something to do; and the details.
    fn on_view(self) -> impl IntoView {
        let s = self.status;
        let power = move || {
            let p = s.power.get();
            let line = if p.low() {
                format!("The battery is low ({}%). Plug it in: the camera stops when it runs out.", p.battery.unwrap_or_default())
            } else if p.hot {
                "This device is hot, so it records at lower quality. Move it out of the sun, or away from heat.".into()
            } else if p.saver {
                return Some(view! { <p class="power">"It runs on its battery, at lower quality. Plug it in for full quality."</p> }.into_any());
            } else {
                return None;
            };
            Some(view! { <p class="power warn" role="status">{icon::todo()}<span>{line}</span></p> }.into_any())
        };
        view! {
            {power}
            <p class="hint">"Keep this page open and in front. Locking the screen or leaving the page stops the camera."</p>
            {self.details_fold()}
        }
    }

    fn details_fold(self) -> impl IntoView {
        let s = self.status;
        let open = self.details;
        view! {
            <button class="quiet" aria-expanded=move || open.get().to_string() aria-controls="cam-details" on:click=move |_| open.update(|d| *d = !*d)>
                {move || if open.get() { "Details ▴" } else { "Details ▾" }}
            </button>
            <Show when=move || open.get()>
                <dl class="facts" id="cam-details">
                    <dt>"Home"</dt>
                    <dd>{move || {
                        let to = if self.lan.get() { "the home computer" } else { "the cloud" };
                        match s.conn.get() {
                            Conn::In(h) => format!("Sending to {h}"),
                            Conn::Waiting => "Waiting to be added".into(),
                            Conn::Away => format!("Can't reach {to}, trying again"),
                            Conn::Refused(e) => format!("Refused by {to}: {e}"),
                            Conn::Looking | Conn::Off => "Connecting…".into(),
                        }
                    }}</dd>
                    <dt>"Videos since it started"</dt>
                    <dd>{move || s.periods.get()}</dd>
                    <dt>"Waiting to be sent"</dt>
                    <dd>{move || match s.outbox.get() { (_, 0) => "Nothing".to_string(), (_, b) => mb(b) }}</dd>
                    <dt>"Picture"</dt>
                    <dd>{move || { let v = s.video.get(); if v.is_empty() { "Not known yet".to_string() } else { v.replace('×', " × ") } }}</dd>
                    <Show when=move || s.power.get() != proto::Power::default()>
                        <dt>"Power"</dt>
                        <dd>{move || power_words(s.power.get())}</dd>
                    </Show>
                </dl>
            </Show>
        }
    }
}

/// When the camera is allowed while the page still waits for it, ask again: Chrome on Linux can
/// leave the first ask unanswered after Allow (seen 2026-12-15; a reload opened it at once).
fn retry_when_allowed(c: &Cam) {
    use wasm_bindgen::JsCast;
    let c = *c;
    spawn_local(async move {
        let perms = util::get(&util::window().navigator(), "permissions");
        if perms.is_undefined() {
            return;
        }
        let q = js_sys::Object::new();
        util::set(&q, "name", "camera");
        let query: js_sys::Function = util::get(&perms, "query").unchecked_into();
        let Ok(asked) = query.call1(&perms, &q) else { return };
        let Ok(status) = util::wait_any(asked).await else { return };
        let st = status.clone();
        let changed = wasm_bindgen::closure::Closure::<dyn FnMut()>::new(move || {
            if util::get(&st, "state").as_string().as_deref() == Some("granted") && c.preview.try_get_untracked() == Some(Preview::Opening) {
                c.show();
            }
        });
        util::set(&status, "onchange", changed.as_ref().clone());
        // lives as long as the browser's permission object; does nothing once the page is gone
        changed.forget();
    });
}

/// The homes to pick from. Full loads: the page reads its home from the address as it opens.
fn pick_home(homes: Vec<Found>) -> impl IntoView {
    view! {
        <ul class="jobs">
            {homes.into_iter().map(|h| view! {
                <li><a class="job" rel="external" href=format!("/camera?site={}", h.id)><span class="t" translate="no">{h.name}</span>{icon::next()}</a></li>
            }).collect_view()}
        </ul>
    }
}

/// The other places this device may be in: the one shown was found by its Wi-Fi, or picked.
fn elsewhere(site: &str, homes: Vec<Found>) -> Option<impl IntoView + use<>> {
    let others: Vec<_> = homes.into_iter().filter(|h| h.id != site).collect();
    (!others.is_empty()).then(|| {
        view! {
            <p class="elsewhere">"Somewhere else? "{others.into_iter().map(|h| view! { <a rel="external" translate="no" href=format!("/camera?site={}", h.id)>{h.name}</a>" " }).collect_view()}</p>
        }
    })
}

/// Why there is no home to record for yet.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Lacks {
    Searching,
    Login,
    /// several, and none is known to be here
    Pick,
    /// the address names a home of somebody else
    Foreign,
    NoHome,
    /// at home, but the home computer names no home
    NotFound,
    /// nobody answers: the strip says so
    Down,
}

fn another_home(a: Option<&Option<Found>>, b: Option<&Option<Found>>) -> bool {
    let key = |f: Option<&Option<Found>>| f.map(|f| f.as_ref().map(|f| (f.id.clone(), f.name.clone(), f.secure.clone())));
    key(a) != key(b)
}

#[component]
#[allow(clippy::too_many_lines, reason = "the page's states, one after the other")]
pub fn CameraPage() -> impl IntoView {
    // here again: nothing was left
    left();
    let frame = expect_context::<Frame>();
    let found = crate::use_site();
    let (searched, signed_in, homes, reload) = (found.searched, found.signed_in, found.found, found.reload);
    let on = RwSignal::new(false);
    // while on, the band says what can't be reached
    let down = follow_answers(found, on.into());
    let lan = Memo::new(move |_| found.lan.get() || (down.get() && at_home()));
    // it was on when this page went away: it goes on without a login, as it did
    let was_on = StoredValue::new(util::local_get(ON).as_deref() == Some("1"));
    let lacks = Memo::new(move |_| {
        let site = found.site.get();
        let known = |id: &str| homes.with(|v| v.iter().any(|h| h.id == id));
        if !searched.get() && !down.get() {
            // one that was on needn't wait for the list
            return (site.is_none() || !was_on.get_value()).then_some(Lacks::Searching);
        }
        if down.get() {
            return (site.is_none() || !was_on.get_value()).then_some(Lacks::Down);
        }
        if lan.get() {
            return homes.with(Vec::is_empty).then_some(Lacks::NotFound);
        }
        if !signed_in.get() {
            return (site.is_none() || !was_on.get_value()).then_some(Lacks::Login);
        }
        match site {
            Some(s) if known(&s.id) || homes.with(Vec::is_empty) => None,
            Some(_) => Some(Lacks::Foreign),
            None if homes.with(Vec::is_empty) => Some(Lacks::NoHome),
            None => Some(Lacks::Pick),
        }
    });
    let find = move |was: Option<&Option<Found>>| {
        // a camera that is on keeps its home
        if on.get() {
            return was.cloned().flatten();
        }
        if lacks.get().is_some() {
            // the page stays while it asks again, or after a stop, without one
            return None;
        }
        // the home computer has one home, whatever an old link says
        if found.lan.get() { homes.with(|v| v.first().cloned()) } else { found.site.get() }
    };
    let home = Memo::new_with_compare(find, another_home);
    let status = Status::new();
    let home_name = Memo::new(move |_| {
        if let Conn::In(h) = status.conn.get() {
            return h;
        }
        let Some(h) = home.get() else { return String::new() };
        let key = format!("hc_home:{}", h.id);
        // before the list comes a home has only its id, which says nothing to people
        if h.name == h.id && !homes.with(|v| v.iter().any(|x| x.id == h.id)) {
            return util::local_get(&key).unwrap_or_else(|| "your home".into());
        }
        util::local_set(&key, &h.name);
        h.name
    });
    let c = Cam {
        frame,
        home,
        home_name,
        lan,
        searched,
        signed_in,
        status,
        video: NodeRef::new(),
        running: StoredValue::new_local(None),
        stream: StoredValue::new_local(None),
        name: RwSignal::new(util::local_get("hc_camera_name").unwrap_or_default()),
        name_err: RwSignal::new(None),
        start_err: RwSignal::new(None),
        preview: RwSignal::new(Preview::Opening),
        slow: RwSignal::new(false),
        stuck: RwSignal::new(false),
        asks: StoredValue::new(0),
        resumed: StoredValue::new(false),
        asked: StoredValue::new(false),
        lens: RwSignal::new(camera::facing()),
        lenses: RwSignal::new(0),
        on,
        starting: RwSignal::new(false),
        off_note: RwSignal::new(None),
        details: RwSignal::new(false),
        joining: RwSignal::new(false),
    };
    // the camera opens once the page knows its home (not on a page that can't record)
    Effect::new(move |opened: Option<bool>| {
        if opened == Some(true) {
            return true;
        }
        let ready = c.home.get().is_some() && c.video.get().is_some();
        if ready {
            c.show();
        }
        ready
    });
    // it was on, or just got its login: on by itself, once the camera and the home are there
    Effect::new(move |_| {
        if c.preview.get() != Preview::Showing || c.home.get().is_none() || !(c.searched.get() || down.get()) {
            return;
        }
        if c.joining.get() {
            if c.signed_in.get() {
                c.joining.set(false);
                c.start(true);
            }
        } else {
            c.resume();
        }
    });
    retry_when_allowed(&c);
    on_cleanup(move || {
        RUNS.with(Clone::clone).set(false);
        if let Some(s) = c.stream.try_get_value().flatten() {
            camera::close(&s);
        }
    });
    Effect::new(move |_| set_title(if c.on.get() { "● Camera on · Old Phone Home Cam" } else { "Camera · Old Phone Home Cam" }));
    // stopped by itself: say why
    Effect::new(move |_| {
        if let Some(why) = c.status.failed.get() {
            // the owner took it out, or it runs elsewhere now: a reload doesn't bring it back
            if matches!(why, Why::Removed | Why::Replaced) {
                util::local_set(ON, "");
            }
            c.let_go(if why == Why::Removed && !c.lan.get_untracked() { OffNote::NotIn { was: true } } else { OffNote::Failed(why) });
        }
    });
    // the cloud doesn't know this camera: nobody would ever see its videos, so it doesn't go on filming
    Effect::new(move |_| {
        if c.status.conn.get() == Conn::Waiting && !c.lan.get_untracked() && c.on.get_untracked() && !c.asked.get_value() {
            util::local_set(ON, "");
            c.let_go(OffNote::NotIn { was: false });
        }
    });
    let logged_in = Callback::new(move |()| {
        frame.say("Logged in.", false);
        reload.run(());
        focus_soon("#cam-h1");
    });
    let instead = move || {
        let l = lacks.get()?;
        Some(match l {
            Lacks::Searching => view! { <p class="lead">"Looking for your home…"</p> }.into_any(),
            Lacks::Down => view! { <p class="lead">"It can start once the home is found."</p> }.into_any(),
            Lacks::Login => view! {
                <p>"Log in first, so that the camera joins your home."</p>
                <LoginForm on_done=logged_in />
                <p class="hint at-home">"No account? At home, on the home Wi-Fi, open the home computer's page on this device instead."</p>
            }
            .into_any(),
            Lacks::Pick => view! { <h2>"Where is this device?"</h2>{pick_home(homes.get())} }.into_any(),
            Lacks::Foreign => view! { <h2>"That home isn't in this account"</h2><p>"Record for one of yours instead:"</p>{pick_home(homes.get())} }.into_any(),
            Lacks::NoHome => {
                view! { <h2>"Add your first camera from the cameras page"</h2><p>"It gets your home ready, and offers this device too."</p><a class="button" href="/watch">"Your cameras"</a> }
                    .into_any()
            }
            Lacks::NotFound => view! { <h2>"This page can't find your home"</h2><p>"On this device, on the home Wi-Fi, open the home computer's own address."</p> }.into_any(),
        })
    };
    let shown = move || c.home.with(Option::is_some);
    view! {
        <div class="cam-page" class:on=move || c.on.get() class:login-page=move || lacks.get() == Some(Lacks::Login)>
            <div class="cam-head">
                <h1 id="cam-h1" tabindex="-1">{move || if c.on.get() { view! { <span translate="no">{c.name.get().trim().to_string()}</span> }.into_any() } else { "Use this device as a camera".into_any() }}</h1>
                {move || shown().then(|| view! { <p class="lead">"for "<span translate="no">{c.home_name.get()}</span></p> })}
                {move || c.home.get().filter(|_| !lan.get() && !c.on.get()).and_then(|h| elsewhere(&h.id, homes.get()))}
            </div>
            {instead}
            <Show when=shown>{c.band()}</Show>
            <Show when=move || c.joining.get() && !signed_in.get()>
                <div class="cam-login login-page"><LoginForm on_done=logged_in /></div>
            </Show>
            <Show when=move || c.on.get()>{c.who()}</Show>
            <div class="cam-pic" hidden=move || !shown()>{c.stage()}</div>
            <Show when=shown>
                <div class="cam-rest"><Show when=move || c.on.get() fallback=move || c.off_view()>{c.on_view()}</Show></div>
                {c.bar()}
            </Show>
        </div>
    }
}
