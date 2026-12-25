//! The camera page (`/camera`, docs/design/04-camera.md): name this device, start it as one of the
//! home's cameras, and see at a glance whether it is on; stop it in one tap. The recording itself
//! is [`crate::camera`].

use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::camera::{self, Conn, NoCamera, Status, Why};
use crate::start::{secure_page, set_title};
use crate::watch::{focus_soon, notice};
use crate::{Found, Frame, util};

/// What the preview shows.
#[derive(Clone, PartialEq, Eq, Debug)]
enum Preview {
    Opening,
    Showing,
    No(NoCamera),
}

/// Why the camera is off, said above the form.
#[derive(Clone, PartialEq, Eq, Debug)]
enum OffNote {
    /// the person stopped it
    Stopped,
    /// it stopped by itself
    Failed(Why),
}

/// The longest camera name (as the camera's settings).
const MAX_NAME: usize = 60;

fn why_words(w: &Why) -> String {
    match w {
        Why::Gone => "The camera was disconnected, or another app took it.".into(),
        Why::NoVideo => "The camera sent no video for 15 seconds. Another app may be using it.".into(),
        Why::Replaced => "This camera was started again somewhere else.".into(),
        Why::Removed => "The owner removed this camera from the home. Started again, it waits for the owner to approve it.".into(),
        Why::Encoder(e) => format!("This browser couldn't make the video ({e})."),
    }
}

fn mb(b: u64) -> String {
    format!("{:.1} MB", b as f64 / 1e6)
}

/// First letter upper-case.
fn cap(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or_default(|f| f.to_uppercase().chain(c).collect())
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

/// Saved while this browser's camera is on: a page that finds it set turns the camera back on.
const ON: &str = "hc_on";

/// The page's state; copied into every closure.
#[derive(Clone, Copy)]
struct Cam {
    frame: Frame,
    site: ReadSignal<Option<Found>>,
    lan: ReadSignal<bool>,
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
    lens: RwSignal<String>,
    lenses: RwSignal<usize>,
    on: RwSignal<bool>,
    starting: RwSignal<bool>,
    off_note: RwSignal<Option<OffNote>>,
    details: RwSignal<bool>,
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
                    self.resume();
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

    fn switch(self) {
        let other = if self.lens.get_untracked() == "user" { "environment" } else { "user" };
        util::local_set("hc_facing", other);
        self.lens.set(other.into());
        self.show();
    }

    /// "Start camera": check the name, then start. `by_person`: pressed, not turned back on.
    fn start(self, by_person: bool) {
        let (Some(site), Some(video)) = (self.site.get_untracked(), self.video.get_untracked()) else { return };
        if self.starting.get_untracked() {
            return;
        }
        let n = self.name.get_untracked().trim().to_string();
        self.start_err.set(None);
        if n.is_empty() || n.chars().count() > MAX_NAME {
            self.name_err.set(Some(if n.is_empty() { "⚠ Give this camera a name." } else { "⚠ Use 60 characters or fewer." }));
            focus_soon("#cam-name");
            return;
        }
        self.name_err.set(None);
        util::local_set("hc_camera_name", &n);
        // turning it back on is for a fresh page only, not after it stops here
        self.resumed.set_value(true);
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
                        self.running.set_value(Some(r));
                        self.off_note.set(None);
                        self.on.set(true);
                        self.frame.say("Camera on.", false);
                        focus_soon("#cam-h1");
                    }
                    Err(e) => {
                        self.start_err.set(Some(if e == camera::OTHER_TAB {
                            "⚠ This browser already runs a camera in another tab. Use that tab, or close it and try again.".into()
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
        self.on.set(false);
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

    /// The camera's picture, with what it is doing on it.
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
            let secure = (self.preview.get() == Preview::No(NoCamera::Insecure)).then(|| self.site.get().and_then(|f| crate::start::camera_href(&f))).flatten();
            let again = (self.blocked() && self.preview.get() != Preview::No(NoCamera::Insecure)) || (self.stuck.get() && self.preview.get() == Preview::Opening);
            Some(view! {
                <div class="msg" id="cam-msg">
                    <span class="t">{t}</span>
                    {(!l.is_empty()).then(|| view! { <span>{l}</span> })}
                    {again.then(|| view! { <button class="onpic" on:click=move |_| self.show()>"Try again"</button> })}
                    {secure.map(|h| view! { <a class="button onpic" href=h>"Open the secure address"</a> })}
                </div>
            })
        };
        view! {
            <div class="stage cam-stage">
                <video node_ref=self.video class:mirror=move || self.lens.get() == "user" autoplay muted playsinline aria-label="What the camera sees"></video>
                <div class="dim" class:on=move || self.blocked() || (self.slow.get() && self.preview.get() == Preview::Opening)></div>
                {move || if self.on.get() {
                    view! { <span class="pbadge live">{if self.status.recording.get() { "Recording" } else { "On" }}</span> }.into_any()
                } else if self.preview.get() == Preview::Showing {
                    view! { <span class="pbadge">"Not recording"</span> }.into_any()
                } else {
                    ().into_any()
                }}
                <Show when=move || self.on.get() && self.status.live.get()>
                    <span class="pbadge right">"Someone is watching"</span>
                </Show>
                {msg}
                <Show when=move || { self.lenses.get() > 1 && !self.on.get() && self.preview.get() == Preview::Showing }>
                    <button class="onpic lens" on:click=move |_| self.switch()>
                        {move || if self.lens.get() == "user" { "Switch to back camera" } else { "Switch to front camera" }}
                    </button>
                </Show>
            </div>
        }
    }

    /// Off: why (if it was on), the name and "Start camera", and what helps.
    fn off_view(self) -> impl IntoView {
        view! {
            {move || self.off_note.get().map(|n| match n {
                OffNote::Stopped => notice("info", "The camera is off.".into(), "This device isn't recording.", None).into_any(),
                OffNote::Failed(w) => notice("danger", "The camera stopped by itself.".into(), format!("{} Start it again below.", why_words(&w)), None).into_any(),
            })}
            <form novalidate on:submit=move |e: leptos::ev::SubmitEvent| { e.prevent_default(); self.start(true) }>
                <div class="field">
                    <label for="cam-name">"Camera name"</label>
                    <p class="hint" id="cam-name-hint">"Where it is, like Front door. The family sees this name."</p>
                    <input id="cam-name" maxlength="60" autocomplete="off" aria-describedby="cam-name-hint cam-name-err" aria-invalid=move || self.name_err.get().is_some().to_string()
                        prop:value=move || self.name.get() on:input=move |e| self.name.set(event_target_value(&e)) />
                    <p class="field-error" id="cam-name-err" role="alert">{move || self.name_err.get()}</p>
                </div>
                <button type="submit" id="cam-start" class="wide" disabled=move || self.blocked() || self.starting.get() aria-busy=move || self.starting.get().to_string()
                    aria-describedby=move || if self.blocked() { "cam-msg" } else { "" }>
                    {move || if self.starting.get() { "Starting…" } else { "Start camera" }}
                </button>
                <p class="field-error" role="alert">{move || self.start_err.get()}</p>
            </form>
            <ul class="tips">
                <li>"Plug it in."</li>
                <li>"Point it at what you want to watch."</li>
                <li>"Keep this page open and in front: locking the screen or closing the page stops the camera."</li>
            </ul>
        }
    }

    /// On: what it does now, what needs a hand, "Stop camera", and the details.
    fn on_view(self) -> impl IntoView {
        let s = self.status;
        let target = move || if self.lan.get() { "the home computer" } else { "the server" };
        let sub = move || match s.conn.get() {
            Conn::Waiting => "Waiting for approval. It records here meanwhile.".to_string(),
            Conn::Away | Conn::Refused(_) => "Videos wait on this device for now.".to_string(),
            Conn::Looking | Conn::Off => format!("Connecting to {}…", target()),
            Conn::In(_) if s.live.get() => "Someone is watching live.".to_string(),
            Conn::In(_) if s.recording.get() => "Something moved. It records until things are still.".to_string(),
            Conn::In(_) => "Records a video when something moves.".to_string(),
        };
        let cam = move || self.name.get().trim().to_string();
        view! {
            <p class="camstatus" role="status">
                <i class="dot live" aria-hidden="true"></i>
                <span>
                    <span class="headline">{move || if s.recording.get() { "Recording a video" } else { "Camera on" }}</span>
                    <span class="sub">{sub}</span>
                </span>
            </p>
            {move || match s.conn.get() {
                Conn::Waiting => Some(notice("warn", format!("Waiting for the owner to approve {}.", cam()), "The owner approves it on the home's page in homecam. Until then it records here and sends the videos later.", None).into_any()),
                Conn::Away => Some(notice("warn", format!("Can't reach {}.", target()), "It keeps recording here and sends the videos when it's back.", None).into_any()),
                Conn::Refused(m) => Some(notice("danger", format!("{} refused this camera.", cap(target())), format!("{}.", cap(&m)), None).into_any()),
                _ => None,
            }}
            {move || s.storage.get().map(|e| notice("danger", "Can't save videos on this device.".into(), format!("{}.", cap(&e)), None))}
            {move || {
                let p = s.power.get();
                if p.low() {
                    Some(notice("warn", format!("The battery is low ({}%).", p.battery.unwrap_or_default()), "Plug it in: the camera stops when the battery runs out.", None).into_any())
                } else if p.hot {
                    Some(notice("warn", "This device is hot.".into(), "It records at lower quality to cool down. Move it out of the sun or away from heat.", None).into_any())
                } else if p.saver {
                    Some(notice("info", "On battery: it records at lower quality.".into(), "Plug it in for full quality.", None).into_any())
                } else {
                    None
                }
            }}
            <button id="cam-stop" class="danger-secondary wide" on:click=move |_| self.stop()>"Stop camera"</button>
            <p class="hint keep">"Keep this page open and in front. Locking the screen or closing the page stops the camera."</p>
            {self.details_fold()}
        }
    }

    fn details_fold(self) -> impl IntoView {
        let s = self.status;
        let open = self.details;
        view! {
            <div class="fold">
                <button class="bare fold-head" aria-expanded=move || open.get().to_string() aria-controls="cam-details" on:click=move |_| open.update(|d| *d = !*d)>
                    <span class="text"><span class="title">"Details"</span></span>
                    <span class="fold-hint">{move || if open.get() { "Hide ▴" } else { "Show ▾" }}</span>
                </button>
                <Show when=move || open.get()>
                    <dl class="facts" id="cam-details">
                        <dt>"Home"</dt>
                        <dd>{move || {
                            let target = if self.lan.get() { "the home computer" } else { "the server" };
                            match s.conn.get() {
                                Conn::In(h) => format!("Sending to {h}"),
                                Conn::Waiting => "Waiting for the owner's approval".into(),
                                Conn::Away => format!("Can't reach {target}, trying again"),
                                Conn::Refused(_) => format!("Refused by {target}"),
                                Conn::Looking | Conn::Off => "Connecting…".into(),
                            }
                        }}</dd>
                        <dt>"Videos since it started"</dt>
                        <dd>{move || s.periods.get()}</dd>
                        <dt>"Waiting to send"</dt>
                        <dd>{move || match s.outbox.get() { (_, 0) => "Nothing".to_string(), (_, b) => mb(b) }}</dd>
                        <dt>"Picture"</dt>
                        <dd>{move || { let v = s.video.get(); if v.is_empty() { "Not known yet".to_string() } else { v.replace('×', " × ") } }}</dd>
                        <Show when=move || s.power.get() != proto::Power::default()>
                            <dt>"Power"</dt>
                            <dd>{move || power_words(s.power.get())}</dd>
                        </Show>
                    </dl>
                </Show>
            </div>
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

/// Inline owner login on `/camera` when opened on the cloud server while signed out.
fn cloud_camera_login(reload: Callback<()>) -> impl IntoView {
    let pw = RwSignal::new(String::new());
    let code = RwSignal::new(String::new());
    let code_step = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let err = RwSignal::new(Option::<String>::None);
    let submit = move |e: leptos::ev::SubmitEvent| {
        e.prevent_default();
        if busy.get_untracked() {
            return;
        }
        let p = pw.get_untracked();
        if p.is_empty() {
            err.set(Some("⚠ Type the owner password.".into()));
            return;
        }
        let c = code.get_untracked();
        busy.set(true);
        err.set(None);
        spawn_local(async move {
            let body = serde_json::json!({ "password": p, "code": c }).to_string();
            match util::fetch_status("/api/login", Some(&body)).await {
                Ok((200, _)) => reload.run(()),
                Ok((401, why)) if why.trim() == "code needed" => {
                    code_step.set(true);
                    err.set(Some("Enter the 6-digit code from your authenticator app.".into()));
                    focus_soon("#cam-login-code");
                }
                Ok((401 | 429, why)) => err.set(Some(format!("⚠ {}", cap(why.trim())))),
                Ok((status, why)) => err.set(Some(format!("⚠ Login failed ({status}): {why}"))),
                Err(e) => err.set(Some(format!("⚠ Couldn't reach the server: {e}"))),
            }
            busy.set(false);
        });
    };
    view! {
        <div class="empty">
            <h2>"Log in to connect this camera"</h2>
            <p>"Sign in to your account to pair this device directly with your home."</p>
            <form novalidate on:submit=submit>
                <div class="field">
                    <label for="cam-login-pw">"Owner password"</label>
                    <input id="cam-login-pw" type="password" autocomplete="current-password"
                        prop:value=move || pw.get() on:input=move |e| pw.set(event_target_value(&e)) />
                </div>
                <Show when=move || code_step.get()>
                    <div class="field">
                        <label for="cam-login-code">"Authenticator code"</label>
                        <input id="cam-login-code" type="text" inputmode="numeric" autocomplete="one-time-code" maxlength="6"
                            prop:value=move || code.get() on:input=move |e| code.set(event_target_value(&e)) />
                    </div>
                </Show>
                <p class="field-error" role="alert">{move || err.get()}</p>
                <button type="submit" class="wide" disabled=move || busy.get()>
                    {move || if busy.get() { "Logging in…" } else { "Log in" }}
                </button>
            </form>
            <p class="hint">"Using a local home computer without an account? Open Old Phone Home Cam at your home computer's LAN address instead."</p>
        </div>
    }
}

/// The other places this device may be in: the one shown was found by its Wi-Fi, or picked.
fn elsewhere(site: &str, homes: Vec<Found>) -> Option<impl IntoView + use<>> {
    let others: Vec<_> = homes.into_iter().filter(|h| h.id != site).collect();
    (!others.is_empty()).then(|| {
        view! {
            <p class="hint">"Somewhere else? "{others.into_iter().map(|h| view! { <a rel="external" href=format!("/camera?site={}", h.id)>{h.name}</a>" " }).collect_view()}</p>
        }
    })
}

#[component]
pub fn CameraPage() -> impl IntoView {
    let found = crate::use_site();
    let c = Cam {
        frame: expect_context::<Frame>(),
        site: found.site,
        lan: found.lan,
        status: Status::new(),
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
        lens: RwSignal::new(camera::facing()),
        lenses: RwSignal::new(0),
        on: RwSignal::new(false),
        starting: RwSignal::new(false),
        off_note: RwSignal::new(None),
        details: RwSignal::new(false),
    };
    // the camera opens once the page knows its home (not on a page that can't record)
    Effect::new(move |opened: Option<bool>| {
        if opened == Some(true) {
            return true;
        }
        let ready = c.site.get().is_some() && c.video.get().is_some();
        if ready {
            c.show();
        }
        ready
    });
    retry_when_allowed(&c);
    on_cleanup(move || {
        if let Some(s) = c.stream.try_get_value().flatten() {
            camera::close(&s);
        }
    });
    Effect::new(move |_| set_title(if c.on.get() { "● Camera on · Old Phone Home Cam" } else { "Camera · Old Phone Home Cam" }));
    // stopped by itself: say why
    Effect::new(move |_| {
        if let Some(why) = c.status.failed.get() {
            c.frame.say(format!("The camera stopped by itself. {}", why_words(&why)), true);
            // the owner took it out, or it runs elsewhere now: a reload doesn't bring it back
            if matches!(why, Why::Removed | Why::Replaced) {
                util::local_set(ON, "");
            }
            c.let_go(OffNote::Failed(why));
        }
    });
    let searched = found.searched;
    let lan = found.lan;
    let signed_in = found.signed_in;
    let homes = found.found;
    let reload = found.reload;
    view! {
        <div class="cam-page">
            <h1 id="cam-h1" tabindex="-1">{move || if c.on.get() { c.name.get().trim().to_string() } else { "Use this device as a camera".into() }}</h1>
            {move || match (c.site.get(), searched.get()) {
                (Some(s), _) => view! {
                    <p class="lead">"For " {s.name}</p>
                    {(!lan.get() && !c.on.get()).then(|| elsewhere(&s.id, homes.get()))}
                }.into_any(),
                (None, false) => view! { <p class="lead">"Looking for your home…"</p> }.into_any(),
                (None, true) if !lan.get() && !signed_in.get() => cloud_camera_login(reload).into_any(),
                (None, true) if !lan.get() && homes.get().len() > 1 => {
                    let list = homes.get();
                    view! {
                        <div class="empty">
                            <h2>"Where is this device?"</h2>
                            <ul class="jobs">
                                {list.into_iter().map(|h| view! {
                                    <li><a class="job" href=format!("/camera?site={}", h.id)><span class="t">{h.name}</span></a></li>
                                }).collect_view()}
                            </ul>
                        </div>
                    }.into_any()
                }
                (None, true) if !lan.get() => view! {
                    <div class="empty">
                        <h2>"Add your first camera from the cameras page"</h2>
                        <p>"Open "<a href="/watch">"your cameras"</a>" and choose “Add camera”; it offers this device too."</p>
                    </div>
                }.into_any(),
                (None, true) => view! {
                    <div class="empty">
                        <h2>"This page can't find your home"</h2>
                        <p>"Open Old Phone Home Cam on this device while it's on the home Wi-Fi, at the home computer's address. The owner sees that address in the home's details, under Open at home."</p>
                    </div>
                }.into_any(),
            }}
            <div class="cam-body" hidden=move || c.site.get().is_none()>
                {c.stage()}
                <Show when=move || c.on.get() fallback=move || c.off_view()>
                    {c.on_view()}
                </Show>
            </div>
        </div>
    }
}
