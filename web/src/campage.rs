//! The camera page (`/camera`): name this device, start it as one of the home's cameras, and see from
//! across the room whether it is on. One band says what the camera does (on, recording, not recording:
//! three shapes, three words); its second line says what's in the way. The recording itself is
//! [`crate::camera`].

use crate::locales::{fill, rich, w};

use domain::Between;
use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::camera::{self, Conn, NoCamera, Status, Why};
use crate::start::{at_home, follow_answers, secure_page, set_title};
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
fn names() -> [&'static str; 5] {
    [w().camera_page.front_door, w().camera_page.kitchen, w().camera_page.living_room, w().camera_page.bedroom, w().camera_page.garden]
}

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

fn tab_storage() -> Option<web_sys::Storage> {
    util::window().session_storage().ok().flatten()
}

/// The page was left with its camera on, which stopped it: its address, once.
pub(crate) fn left() -> Option<String> {
    let s = tab_storage()?;
    let url = s.get_item(LEFT).ok().flatten()?;
    let _ = s.remove_item(LEFT);
    url.starts_with("/camera").then_some(url)
}

fn mb(b: u64) -> String {
    let tenths = (b as f64 / 1e6 * 10.0).round() as u64;
    let whole = crate::locales::whole(tenths / 10);
    fill(w().camera_page.queue_mb, &[("size", &format!("{whole}{}{}", w().dates.decimal_sep, tenths % 10))])
}

/// "It keeps a video when something moves, and a picture every minute.": as the owner set it.
fn keeps(b: Between) -> String {
    match b {
        Between::Nothing => w().camera_page.keeps_motion.into(),
        Between::Pictures { every_s: 60 } => w().camera_page.keeps_minute.into(),
        Between::Pictures { every_s } if every_s > 0 && every_s % 60 == 0 => {
            let n = every_s / 60;
            let template = if crate::locales::lang().one(i64::from(n)) { w().camera_page.keeps_minutes_one } else { w().camera_page.keeps_minutes_other };
            fill(template, &[("n", &n)])
        }
        Between::Pictures { every_s: n } => {
            let template = if crate::locales::lang().one(i64::from(n)) { w().camera_page.keeps_seconds_one } else { w().camera_page.keeps_seconds_other };
            fill(template, &[("n", &n)])
        }
        Between::Video { .. } => w().camera_page.keeps_low.into(),
    }
}

/// "Battery 80%, charging", "Battery 15%", plus "hot".
fn power_words(p: domain::Power) -> String {
    let mut v = vec![];
    match (p.battery, p.charging) {
        (Some(b), Some(true)) => v.push(fill(w().camera_page.battery_charging, &[("b", &b)])),
        (Some(b), _) => v.push(fill(w().camera_page.battery, &[("b", &b)])),
        (None, Some(true)) => v.push(w().camera_page.charging.into()),
        (None, Some(false)) => v.push(w().camera_page.on_battery.into()),
        (None, None) => {}
    }
    if p.hot {
        v.push(if v.is_empty() { w().camera_page.power_hot } else { w().camera_trouble.hot }.into());
    }
    if p.saver {
        v.push(if v.is_empty() { w().camera_page.power_saver } else { w().camera_trouble.lower_quality_to_save_power }.into());
    }
    v.join(w().shared.list_separator)
}

/// The page's state; copied into every closure.
#[derive(Clone, Copy)]
struct Camera {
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

impl Camera {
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
        if let Some(s) = tab_storage() {
            let _ = match self.home.get_untracked().filter(|_| on) {
                Some(h) => s.set_item(LEFT, &format!("/camera?home_id={}", h.id)),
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
        let (Some(home_id), Some(video)) = (self.home.get_untracked(), self.video.get_untracked()) else { return };
        if self.starting.get_untracked() {
            return;
        }
        let n = self.name.get_untracked().trim().to_string();
        self.start_err.set(None);
        if n.is_empty() || n.chars().count() > MAX_NAME {
            self.name_err.set(Some(if n.is_empty() { w().camera_page.give_this_camera_a_name } else { w().camera_page.use_at_most_60_characters }));
            focus_soon("#camera-name");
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
                Ok(st) => match camera::start(home_id.id, n, video, st, self.status, by_person).await {
                    Ok(r) => {
                        util::local_set(ON, "1");
                        // the page was left meanwhile
                        if self.running.try_set_value(Some(r)).is_some() {
                            return;
                        }
                        self.off_note.set(None);
                        self.turned(true);
                        self.frame.say(w().camera_page.camera_on, false);
                        focus_soon("#camera-h1");
                    }
                    Err(e) => {
                        self.start_err.set(Some(if matches!(e, camera::StartError::OtherTab) {
                            w().camera_trouble.this_browser_already_runs_a.into()
                        } else {
                            fill(w().camera_trouble.couldnt_start_the_camera_try, &[("e", &e.words())])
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
        focus_soon("#camera-start");
    }

    fn stop(self) {
        util::local_set(ON, "");
        self.let_go(OffNote::Stopped);
        self.frame.say(w().camera_page.camera_off, false);
    }

    /// What the camera does. One that can't keep its videos isn't recording, whatever moves.
    fn does(self) -> Does {
        if !self.on.get() || self.status.storage.get().is_some() {
            Does::Nothing
        } else if self.status.is_recording.get() {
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
                OffNote::Stopped => w().camera_page.you_stopped_it_nothing_is.to_string(),
                OffNote::Failed(Why::Gone) => w().camera_trouble.the_camera_was_unplugged_or.into(),
                OffNote::Failed(Why::NoVideo) => w().camera_trouble.the_camera_gave_no_video.into(),
                OffNote::Failed(Why::Replaced) => w().camera_trouble.it_was_started_again_somewhere.into(),
                OffNote::Failed(Why::Removed) => fill(w().camera_trouble.removed, &[("home", &home)]),
                OffNote::Failed(Why::Encoder(e)) => fill(w().camera_trouble.this_browser_couldnt_make_the, &[("e", &e)]),
                OffNote::NotIn { was: true } => fill(w().camera_trouble.not_in_any_more_nobody, &[("home", &home)]),
                OffNote::NotIn { was: false } => fill(w().camera_trouble.not_in_nobody_sees_its, &[("home", &home)]),
            };
            return (false, line);
        }
        if let Some(e) = s.storage.get() {
            let full = e.to_lowercase().contains("quota") || e.to_lowercase().contains("space");
            return (true, if full { w().camera_trouble.this_device_is_full_make.into() } else { fill(w().camera_trouble.it_cant_save_videos_on, &[("e", &e)]) });
        }
        let to = if self.lan.get() { w().camera_page.the_home } else { w().camera_page.the_cloud };
        let away = matches!(s.conn.get(), Conn::Away);
        if s.full() {
            return (true, if away { fill(w().camera_trouble.disk_full_offline, &[("to", &to)]) } else { w().camera_trouble.disk_full.into() });
        }
        match s.conn.get() {
            Conn::Waiting => (true, w().camera_trouble.one_step_left_on_your.into()),
            Conn::Away => (true, fill(w().camera_trouble.it_cant_reach_it_keeps, &[("to", &to)])),
            Conn::Refused(e) if e.contains("out of date") => (true, w().camera_trouble.this_page_is_out_of.into()),
            Conn::Refused(e) if e.contains("home network") => (true, w().camera_trouble.this_device_isnt_on_the.into()),
            Conn::Refused(e) => (true, fill(if self.lan.get() { w().camera_trouble.refused_home } else { w().camera_trouble.refused_cloud }, &[("error", &e.trim_end_matches('.'))])),
            _ if s.is_recording.get() => (false, w().camera_page.something_is_moving.into()),
            Conn::Looking | Conn::Off => (false, w().camera_page.connecting.into()),
            Conn::In(_) => (false, keeps(s.between.get())),
        }
    }

    /// What the camera does, to be read from across the room.
    fn band(self) -> impl IntoView {
        let does = Memo::new(move |_| self.does());
        let second = Memo::new(move |_| self.second());
        let action = move || match (self.off_note.get().filter(|_| !self.on.get()), self.status.conn.get()) {
            (Some(OffNote::NotIn { .. }), _) if self.signed_in.get() => Some(view! { <button on:click=move |_| self.start(true)>{w().camera_trouble.add_it_again}</button> }.into_any()),
            (Some(OffNote::NotIn { .. }), _) => Some(
                view! {
                    <Show when=move || !self.joining.get()>
                        <button on:click=move |_| { self.joining.set(true); focus_soon("#owner-pw"); }>{w().camera_trouble.log_in_and_add_it}</button>
                    </Show>
                }
                .into_any(),
            ),
            // it comes back on by itself
            (_, Conn::Refused(e)) if e.contains("out of date") => {
                Some(view! { <button on:click=|_| { let _ = util::window().location().reload(); }>{w().camera_trouble.load_it_again}</button> }.into_any())
            }
            _ => None,
        };
        view! {
            <Show when=move || self.on.get() || self.off_note.with(Option::is_some)>
                <section class="band" class:rec=move || does.get() == Does::Recording class:not=move || does.get() == Does::Nothing aria-label=w().camera_page.what_the_camera_does>
                    {move || match does.get() {
                        Does::Nothing => icon::offline().into_any(),
                        _ => view! { <svg class="eye" viewBox="0 0 52 52" aria-hidden="true"><circle class="ball" cx="26" cy="26" r="26" /><circle class="iris" cx="26" cy="26" r="14" /><circle class="glint" cx="34" cy="17" r="6" /></svg> }.into_any(),
                    }}
                    <div role="status">
                        <p class="big">{move || match does.get() { Does::On => w().camera_page.on, Does::Recording => w().camera_page.recording, Does::Nothing => w().camera_page.not_recording }}</p>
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
            (true, _) => w().camera_page.someone_is_speaking_to_you,
            (_, true) => w().camera_page.someone_is_watching_live,
            _ => "",
        };
        view! {
            <div class="who">
                <p class="there" role="status">{there}</p>
                <Show when=move || s.needs_tap.get()>
                    <p class="tap"><span>{w().camera_page.someone_spoke_to_you_but}</span>
                        <button class="secondary" on:click=move |_| s.needs_tap.set(false)>{w().camera_page.let_it_speak}</button></p>
                </Show>
                <p>{move || if self.lan.get() { w().camera_trouble.anyone_on_this_wi_fi } else { w().camera_trouble.only_people_with_the_password }}</p>
            </div>
        }
    }

    /// The camera's picture, or why there's none.
    fn stage(self) -> impl IntoView {
        let msg = move || {
            let (t, l) = match self.preview.get() {
                Preview::Opening if self.stuck.get() => (w().camera_trouble.the_camera_hasnt_opened, w().camera_trouble.if_you_chose_allow_try.to_string()),
                Preview::Opening if self.slow.get() => (w().camera_page.opening_the_camera, w().camera_trouble.if_your_browser_asks_to.to_string()),
                Preview::Opening | Preview::Showing => return None,
                Preview::No(NoCamera::Blocked) => (w().camera_trouble.cant_use_the_camera, w().camera_trouble.allow_the_camera_for_this.to_string()),
                Preview::No(NoCamera::Missing) => (w().camera_trouble.no_camera_found, w().camera_trouble.this_device_has_no_camera.to_string()),
                Preview::No(NoCamera::Busy) => (w().camera_trouble.the_camera_is_busy, w().camera_trouble.another_app_is_using_it.to_string()),
                Preview::No(NoCamera::Other(e)) => (w().camera_trouble.cant_use_the_camera, fill(w().camera_trouble.preview_error, &[("error", &e)])),
                Preview::No(NoCamera::Insecure) => (w().camera_trouble.this_address_cant_use_the, w().camera_trouble.browsers_allow_the_camera_only.to_string()),
            };
            let insecure = self.preview.get() == Preview::No(NoCamera::Insecure);
            let secure = insecure.then(|| self.home.get().and_then(|f| crate::start::camera_href(&f))).flatten();
            let again = (self.blocked() && !insecure) || (self.stuck.get() && self.preview.get() == Preview::Opening);
            Some(view! {
                <div class="msg" id="camera-msg">
                    <span class="t">{t}</span>
                    <span>{l}</span>
                    {again.then(|| view! { <button class="onpic" on:click=move |_| self.show()>{w().shared.try_again}</button> })}
                    {match secure {
                        Some(h) => Some(view! { <a class="button onpic" href=h>{w().camera_trouble.open_the_secure_address}</a> }.into_any()),
                        None if insecure => Some(view! { <span>{w().camera_trouble.this_home_has_none_yet}</span> }.into_any()),
                        None => None,
                    }}
                </div>
            })
        };
        view! {
            <div class="stage camera-stage">
                <video node_ref=self.video class:mirror=move || self.lens.get() == "user" autoplay muted playsinline aria-label=w().camera_page.what_the_camera_sees></video>
                <div class="dim" class:on=move || self.blocked() || (self.slow.get() && self.preview.get() == Preview::Opening)></div>
                {msg}
                <Show when=move || { self.lenses.get() > 1 && !self.on.get() && self.preview.get() == Preview::Showing }>
                    <button class="onpic lens" on:click=move |_| self.switch()>
                        {move || if self.lens.get() == "user" { w().camera_page.switch_to_back_camera } else { w().camera_page.switch_to_front_camera }}
                    </button>
                </Show>
            </div>
        }
    }

    /// Off: the name, and what helps.
    fn off_view(self) -> impl IntoView {
        view! {
            <form id="camera-form" novalidate on:submit=move |e: leptos::ev::SubmitEvent| { e.prevent_default(); self.start(true) }>
                <div class="field">
                    <label for="camera-name">{w().camera_page.name}</label>
                    <p class="hint" id="camera-name-hint">{w().camera_page.where_it_is}</p>
                    <input id="camera-name" maxlength="60" autocomplete="off" enterkeyhint="done" aria-describedby="camera-name-hint camera-name-err" aria-invalid=move || self.name_err.get().is_some().to_string()
                        prop:value=move || self.name.get() on:input=move |e| { self.name.set(event_target_value(&e)); self.name_err.set(None); } />
                    <p class="field-error" id="camera-name-err" role="alert">{move || self.name_err.get()}</p>
                </div>
                <div class="names" role="group" aria-label=w().camera_page.names_to_tap>
                    {names().map(|n| view! {
                        <button type="button" class="chip" aria-pressed=move || self.name.with(|x| x.trim() == n).to_string() on:click=move |_| { self.name.set(n.into()); self.name_err.set(None); }>{n}</button>
                    }).collect_view()}
                </div>
            </form>
            <p>{w().camera_trouble.plug_it_in_and_keep}</p>
            <p><b>{w().camera_page.people_here_will_be_filmed}</b></p>
        }
    }

    /// The one button, always in view: "Start camera" or "Stop camera".
    fn bar(self) -> impl IntoView {
        view! {
            <div class="camera-bar">
                <Show when=move || self.on.get() fallback=move || view! {
                    <p class="field-error" role="alert">{move || self.start_err.get()}</p>
                    <button type="submit" form="camera-form" id="camera-start" disabled=move || self.blocked() || self.starting.get() aria-busy=move || self.starting.get().to_string()
                        aria-describedby=move || if self.blocked() { "camera-msg" } else { "" }>
                        {move || if self.starting.get() { w().camera_page.starting } else { w().camera_page.start_camera }}
                    </button>
                }>
                    <button id="camera-stop" class="secondary" on:click=move |_| self.stop()>{w().camera_page.stop_camera}</button>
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
                fill(w().camera_trouble.low_battery, &[("battery", &p.battery.unwrap_or_default())])
            } else if p.hot {
                w().camera_trouble.this_device_is_hot_so.into()
            } else if p.saver {
                return Some(view! { <p class="power">{w().camera_trouble.it_runs_on_its_battery}</p> }.into_any());
            } else {
                return None;
            };
            Some(view! { <p class="power warn" role="status">{icon::todo()}<span>{line}</span></p> }.into_any())
        };
        view! {
            {power}
            <p class="hint">{w().camera_page.keep_this_page_open_and}</p>
            {self.details_fold()}
        }
    }

    fn details_fold(self) -> impl IntoView {
        let s = self.status;
        let open = self.details;
        view! {
            <button class="quiet" aria-expanded=move || open.get().to_string() aria-controls="camera-details" on:click=move |_| open.update(|d| *d = !*d)>
                {move || if open.get() { w().camera_page.details } else { w().camera_page.details_2 }}
            </button>
            <Show when=move || open.get()>
                <dl class="facts" id="camera-details">
                    <dt>{w().camera_page.home}</dt>
                    <dd>{move || {
                        let to = if self.lan.get() { w().camera_page.the_home_computer } else { w().camera_page.the_cloud };
                        match s.conn.get() {
                            Conn::In(h) => fill(w().camera_page.sending_to, &[("h", &h)]),
                            Conn::Waiting => w().camera_page.waiting_to_be_added.into(),
                            Conn::Away => fill(w().camera_trouble.cant_reach_trying_again, &[("to", &to)]),
                            Conn::Refused(e) => fill(w().camera_trouble.refused_by, &[("to", &to), ("e", &e)]),
                            Conn::Looking | Conn::Off => w().camera_page.connecting.into(),
                        }
                    }}</dd>
                    <dt>{w().camera_page.videos_since_it_started}</dt>
                    <dd>{move || s.recordings.get()}</dd>
                    <dt>{w().camera_page.waiting_to_be_sent}</dt>
                    <dd>{move || match s.outbox.get() { (_, 0) => w().camera_page.nothing.to_string(), (_, b) => mb(b) }}</dd>
                    <dt>{w().camera_page.picture}</dt>
                    <dd>{move || { let v = s.video.get(); if v.is_empty() { w().camera_page.not_known_yet.to_string() } else { v.replace('×', " × ") } }}</dd>
                    <Show when=move || s.power.get() != domain::Power::default()>
                        <dt>{w().camera_page.power}</dt>
                        <dd>{move || power_words(s.power.get())}</dd>
                    </Show>
                </dl>
            </Show>
        }
    }
}

/// When the camera is allowed while the page still waits for it, ask again: Chrome on Linux can
/// leave the first ask unanswered after Allow (seen 2026-12-15; a reload opened it at once).
fn retry_when_allowed(c: &Camera) {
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
                <li><a class="job" rel="external" href=format!("/camera?home_id={}", h.id)><span class="t" translate="no">{h.name}</span>{icon::next()}</a></li>
            }).collect_view()}
        </ul>
    }
}

/// The other places this device may be in: the one shown was found by its Wi-Fi, or picked.
fn elsewhere(home_id: &str, homes: Vec<Found>) -> Option<impl IntoView + use<>> {
    let others: Vec<_> = homes.into_iter().filter(|h| h.id != home_id).collect();
    (!others.is_empty()).then(|| {
        view! {
            <p class="elsewhere">{rich(w().camera_trouble.elsewhere, |key| (key == "homes").then(|| {
                others.iter().map(|h| view! { <a rel="external" translate="no" href=format!("/camera?home_id={}", h.id)>{h.name.clone()}</a>" " }).collect_view().into_any()
            }))}</p>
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
    let found = crate::use_home();
    let (searched, signed_in, homes, reload) = (found.searched, found.signed_in, found.found, found.reload);
    let on = RwSignal::new(false);
    // while on, the band says what can't be reached
    let down = follow_answers(found, on.into());
    let lan = Memo::new(move |_| found.lan.get() || (down.get() && at_home()));
    // it was on when this page went away: it goes on without a login, as it did
    let was_on = StoredValue::new(util::local_get(ON).as_deref() == Some("1"));
    let lacks = Memo::new(move |_| {
        let home_id = found.chosen.get();
        let known = |id: &str| homes.with(|v| v.iter().any(|h| h.id == id));
        if !searched.get() && !down.get() {
            // one that was on needn't wait for the list
            return (home_id.is_none() || !was_on.get_value()).then_some(Lacks::Searching);
        }
        if down.get() {
            return (home_id.is_none() || !was_on.get_value()).then_some(Lacks::Down);
        }
        if lan.get() {
            return homes.with(Vec::is_empty).then_some(Lacks::NotFound);
        }
        if !signed_in.get() {
            return (home_id.is_none() || !was_on.get_value()).then_some(Lacks::Login);
        }
        match home_id {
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
        if found.lan.get() { homes.with(|v| v.first().cloned()) } else { found.chosen.get() }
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
            return util::local_get(&key).unwrap_or_else(|| w().camera_page.your_home.into());
        }
        util::local_set(&key, &h.name);
        h.name
    });
    let c = Camera {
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
    Effect::new(move |_| set_title(if c.on.get() { w().page.title_camera_on } else { w().page.title_camera }));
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
        frame.say(w().shared.logged_in, false);
        reload.run(());
        focus_soon("#camera-h1");
    });
    let instead = move || {
        let l = lacks.get()?;
        Some(match l {
            Lacks::Searching => view! { <p class="lead">{w().camera_page.looking_for_your_home}</p> }.into_any(),
            Lacks::Down => view! { <p class="lead">{w().camera_trouble.it_can_start_once_the}</p> }.into_any(),
            Lacks::Login => view! {
                <p>{w().camera_trouble.log_in_first_so_that}</p>
                <LoginForm on_done=logged_in />
                <p class="hint at-home">{w().camera_trouble.no_account_at_home_on}</p>
            }
            .into_any(),
            Lacks::Pick => view! { <h2>{w().camera_page.where_is_this_device}</h2>{pick_home(homes.get())} }.into_any(),
            Lacks::Foreign => view! { <h2>{w().camera_trouble.that_home_isnt_in_this}</h2><p>{w().camera_page.record_for_one_of_yours}</p>{pick_home(homes.get())} }.into_any(),
            Lacks::NoHome => {
                view! { <h2>{w().camera_page.add_your_first_camera_from}</h2><p>{w().camera_page.it_gets_your_home_ready}</p><a class="button" href="/watch">{w().shared.your_cameras}</a> }.into_any()
            }
            Lacks::NotFound => view! { <h2>{w().camera_trouble.this_page_cant_find_your}</h2><p>{w().camera_page.on_this_device_on_the}</p> }.into_any(),
        })
    };
    let shown = move || c.home.with(Option::is_some);
    view! {
        <div class="camera-page" class:on=move || c.on.get() class:login-page=move || lacks.get() == Some(Lacks::Login)>
            <div class="camera-head">
                <h1 id="camera-h1" tabindex="-1">{move || if c.on.get() { view! { <span translate="no">{c.name.get().trim().to_string()}</span> }.into_any() } else { w().shared.use_as_camera.into_any() }}</h1>
                {move || shown().then(|| view! { <p class="lead">{rich(w().camera_page.href_home, |key| (key == "home").then(|| view! { <span translate="no">{c.home_name.get()}</span> }.into_any()))}</p> })}
                {move || c.home.get().filter(|_| !lan.get() && !c.on.get()).and_then(|h| elsewhere(&h.id, homes.get()))}
            </div>
            {instead}
            <Show when=shown>{c.band()}</Show>
            <Show when=move || c.joining.get() && !signed_in.get()>
                <div class="camera-login login-page"><LoginForm on_done=logged_in /></div>
            </Show>
            <Show when=move || c.on.get()>{c.who()}</Show>
            <div class="camera-pic" hidden=move || !shown()>{c.stage()}</div>
            <Show when=shown>
                <div class="camera-rest"><Show when=move || c.on.get() fallback=move || c.off_view()>{c.on_view()}</Show></div>
                {c.bar()}
            </Show>
        </div>
    }
}
