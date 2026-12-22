//! The home's day recap, as our server sums it up: the "Yesterday" card on the overview and the
//! Day page (`#recap=2026-12-19&home=<site>`). Shown only where the server has one: the home
//! computer's own page has none, and shows nothing (no teaser, no upsell).

use leptos::prelude::*;
use leptos::task::spawn_local;
use proto::{CameraDay, DayRecap, DayVideo, Moment, Ms, Query, days_from_civil};
use wasm_bindgen::JsValue;

use super::time::{DAY, day_label, hm, midnight, stamp};
use super::view::want_video;
use super::{Ctx, HomeCtx, blob_url, focus_soon, hash, history_go, push_url, replace_url};
use crate::util;

const HOUR: Ms = 3_600_000;
/// how far back the Day page goes (the server keeps recaps this long)
const KEEP_DAYS: Ms = 30;
/// moments on the card
const CARD_MOMENTS: usize = 4;

/// The Day page over the overview: which home and day it shows, and the day an address asks for
/// until its home shows.
#[derive(Clone, Copy)]
pub(super) struct Recaps {
    pub open: RwSignal<Option<(HomeCtx, String)>>,
    /// the page has a history entry this page pushed (back closes it)
    pushed: StoredValue<bool>,
    /// (home, day) from the address
    wanted: RwSignal<Option<(Option<String>, String)>>,
    /// play the day's video as soon as the page shows
    play: StoredValue<bool>,
}

/// The Day page's address: (home, day).
fn address() -> Option<(Option<String>, String)> {
    let (mut home, mut day) = (None, None);
    for part in hash().trim_start_matches('#').split('&') {
        match part.split_once('=') {
            Some(("recap", v)) if parse_day(v).is_some() => day = Some(v.to_string()),
            Some(("home", v)) if !v.is_empty() => home = Some(v.to_string()),
            _ => {}
        }
    }
    Some((home, day?))
}

fn url(site: &str, day: &str) -> String {
    format!("#recap={day}&home={site}")
}

/// `2026-12-19` as days since 1970.
fn parse_day(s: &str) -> Option<i64> {
    let mut it = s.split('-').map(|x| x.parse::<i64>().ok());
    let (y, m, d) = (it.next()??, it.next()??, it.next()??);
    ((1..=12).contains(&m) && (1..=31).contains(&d)).then(|| days_from_civil(y, m, d))
}

/// The day's midnight in the home's time zone.
fn day_ms(day: &str, tz: &str) -> Option<Ms> {
    parse_day(day).map(|d| midnight(d * DAY + DAY / 2, tz))
}

impl Recaps {
    pub(super) fn new() -> Self {
        let r = Self { open: RwSignal::new(None), pushed: StoredValue::new(false), wanted: RwSignal::new(address()), play: StoredValue::new(false) };
        // back and forward: the page follows the address
        let popped = window_event_listener(leptos::ev::popstate, move |_| match address() {
            None => {
                if r.open.with_untracked(Option::is_some) {
                    r.open.set(None);
                    r.pushed.set_value(false);
                }
            }
            Some((home, day)) => match r.open.get_untracked() {
                Some((h, _)) if home.as_ref().is_none_or(|s| h.site.with_untracked(|x| &x.id == s)) => r.open.set(Some((h, day))),
                _ => {
                    r.pushed.set_value(true);
                    r.wanted.set(Some((home, day)));
                }
            },
        });
        on_cleanup(move || popped.remove());
        r
    }

    /// From a home's card.
    fn show(self, home: HomeCtx, day: String) {
        push_url(&url(&home.site.with_untracked(|s| s.id.clone()), &day));
        self.pushed.set_value(true);
        self.open.set(Some((home, day)));
        util::window().scroll_to_with_x_and_y(0.0, 0.0);
        focus_soon("#recap-title");
    }

    /// Another day, in place.
    fn go(self, day: String) {
        let Some((home, _)) = self.open.get_untracked() else { return };
        replace_url(&url(&home.site.with_untracked(|s| s.id.clone()), &day));
        self.open.set(Some((home, day)));
    }

    /// "‹ Cameras"
    fn back(self) {
        if self.pushed.get_value() {
            history_go(-1);
        } else {
            replace_url("/watch");
            self.open.set(None);
        }
        focus_soon(".recap-card .see");
    }
}

/// "02:10–05:40", "since 22:00", "all day".
fn span_words(g: [Ms; 2], r: &DayRecap, tz: &str) -> String {
    match (g[0] <= r.start + 60_000, g[1] >= r.end - 60_000) {
        (true, true) => "all day".into(),
        (false, true) => format!("from {}", hm(g[0], tz)),
        (true, false) => format!("until {}", hm(g[1], tz)),
        (false, false) => format!("{}–{}", hm(g[0], tz), hm(g[1], tz)),
    }
}

/// The Check lines: "Kitchen recorded nothing 02:10–05:40."
fn checks(r: &DayRecap, tz: &str) -> Vec<String> {
    r.cameras
        .iter()
        .filter(|c| !c.gaps.is_empty())
        .map(|c| {
            let spans: Vec<String> = c.gaps.iter().map(|g| span_words(*g, r, tz)).collect();
            let all = match spans.as_slice() {
                [one] => one.clone(),
                [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
                [] => String::new(),
            };
            format!("{} recorded nothing {all}.", c.name)
        })
        .collect()
}

fn videos(n: u32) -> String {
    if n == 1 { "1 video".into() } else { format!("{n} videos") }
}

/// "14 videos · busiest 18:00–19:00 · Kitchen most active", or the quiet day's words.
fn line(r: &DayRecap, tz: &str) -> String {
    let n = r.videos();
    if n == 0 {
        return if r.complete() { "A quiet day: no movement.".into() } else { "No movement recorded.".into() };
    }
    let mut parts = vec![videos(n)];
    if let Some(h) = r.busiest_hour() {
        let at = r.start + h as Ms * HOUR;
        parts.push(format!("busiest {}–{}", hm(at, tz), hm(at + HOUR, tz)));
    }
    if let Some(c) = r.most_active() {
        parts.push(format!("{} most active", c.name));
    }
    parts.join(" · ")
}

/// "3 min", "1 h 12 min", "40 s"
fn moving_words(ms: Ms) -> String {
    let s = ms / 1000;
    match s {
        ..60 => format!("{s}\u{a0}s"),
        60..3600 => format!("{}\u{a0}min", s / 60),
        _ => format!("{}\u{a0}h {}\u{a0}min", s / 3600, s / 60 % 60),
    }
}

fn camera_name(r: &DayRecap, id: &str) -> String {
    r.cameras.iter().find(|c| c.camera == id).map_or_else(|| id.to_string(), |c| c.name.clone())
}

/// A moment's picture, cropped around what moved; it opens that video.
#[component]
fn MomentPic(m: Moment, name: String, tz: String, day: String) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let src = RwSignal::new(None::<String>);
    let hash = m.picture.clone();
    spawn_local(async move {
        let Some(c) = ctx.client.get_untracked() else { return };
        if let Some(u) = ctx.pics.url(&c, &hash).await {
            src.try_set(Some(u));
        }
    });
    let [x, y, w, h] = m.crop.map(|v| f64::from(v.max(0.01)));
    let style = format!("width:{:.3}%;height:{:.3}%;left:{:.3}%;top:{:.3}%", 100.0 / w, 100.0 / h, -100.0 * x / w, -100.0 * y / h);
    let label = format!("{} · {name}", hm(m.start, &tz));
    let (camera, period) = (m.camera, m.period);
    let open = move |_| {
        want_video(&camera, &period);
        // the camera's view, on that day, playing it; back returns here
        let _ = util::window().location().set_hash(&format!("camera={camera}&day={day}"));
    };
    view! {
        <button class="moment" on:click=open aria-label=format!("Play the video of {label}")>
            <span class="pic">
                {move || src.get().map(|u| view! { <img src=u alt="" style=style.clone() /> })}
            </span>
            <span class="label">{label.clone()}</span>
        </button>
    }
}

/// Movement by hour, brighter for more.
#[component]
fn Strip(c: CameraDay, start: Ms, tz: String) -> impl IntoView {
    let peak = c.hours.iter().copied().max().unwrap_or(0).max(1);
    let busiest = c.hours.iter().enumerate().filter(|(_, m)| **m > 0).max_by_key(|(_, m)| **m).map(|(h, _)| h);
    let mut label = busiest.map_or_else(|| "No movement".to_string(), |h| format!("Movement by hour; most at {}", hm(start + h as Ms * HOUR, &tz)));
    if !c.gaps.is_empty() {
        label.push_str("; striped hours recorded nothing");
    }
    let n = c.hours.len().max(1);
    let ticks = (0..c.hours.len()).step_by(6).map(move |h| (h, hm(start + h as Ms * HOUR, &tz)));
    view! {
        <div class="strip" role="img" aria-label=label>
            <div class="cells" style=format!("grid-template-columns:repeat({n},1fr)")>
                {c.hours.iter().enumerate().map(|(h, m)| {
                    let a = if *m == 0 { 0.0 } else { 0.25 + 0.75 * *m as f64 / peak as f64 };
                    // most of the hour recorded nothing: not quiet, not recording
                    let (h0, h1) = (start + h as Ms * HOUR, start + (h as Ms + 1) * HOUR);
                    let off: Ms = c.gaps.iter().map(|g| (g[1].min(h1) - g[0].max(h0)).max(0)).sum();
                    let gap = off > HOUR / 2;
                    view! { <span class:gap=gap style=format!("--a:{a:.2}")></span> }
                }).collect_view()}
            </div>
            <div class="ticks" aria-hidden="true">
                {ticks.map(|(h, t)| view! { <span style=format!("left:{:.2}%", 100.0 * h as f64 / n as f64)>{t}</span> }).collect_view()}
            </div>
        </div>
    }
}

/// Ask the server for a home's day; `None` when it has none (or isn't a server).
async fn read(ctx: Ctx, site: String, day: String) -> Result<Option<DayRecap>, String> {
    let c = ctx.client.get_untracked().ok_or("disconnected")?;
    c.query::<Option<DayRecap>>(Query::DayRecap { site, day }).await
}

/// The "Yesterday" card, when the server has yesterday's recap; it also opens the Day page an
/// address asks for, once its home shows.
#[component]
pub(super) fn RecapCard(home: HomeCtx) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let recaps = expect_context::<Recaps>();
    let tz = move || home.tz();
    let site = move || home.site.with(|s| s.id.clone());
    let yesterday = Memo::new(move |_| {
        let tz = tz();
        stamp(midnight(midnight(ctx.now.get(), &tz) - DAY / 2, &tz), &tz, false)
    });
    let recap = RwSignal::new(None::<DayRecap>);
    Effect::new(move |_| {
        let (day, site) = (yesterday.get(), site());
        if !ctx.connected.get() {
            return;
        }
        ctx.connects.track();
        spawn_local(async move {
            if let Ok(r) = read(ctx, site, day).await {
                recap.try_set(r);
            }
        });
    });
    // the Day page the address asked for
    Effect::new(move |_| {
        let Some((want, day)) = recaps.wanted.get() else { return };
        if want.as_ref().is_none_or(|w| *w == site()) {
            recaps.wanted.set(None);
            recaps.open.set(Some((home, day)));
        }
    });
    move || {
        recap.get().map(|r| {
            let tz = tz();
            let checks = checks(&r, &tz);
            let line = line(&r, &tz);
            let moments: Vec<Moment> = top(&r, CARD_MOMENTS);
            let day = r.day.clone();
            let (open, watch) = (StoredValue::new(day), r.video.clone());
            view! {
                <section class="recap-card" aria-labelledby=format!("rc-{}", r.site)>
                    <div class="rc-head">
                        <h2 id=format!("rc-{}", r.site)>"Yesterday"</h2>
                        <p class="rc-line">{line}</p>
                    </div>
                    {(!checks.is_empty()).then(|| view! {
                        <ul class="rc-checks">{checks.into_iter().map(|c| view! { <li><span class="dot warn" aria-hidden="true"></span>{c}</li> }).collect_view()}</ul>
                    })}
                    {(!moments.is_empty()).then(|| view! {
                        <div class="moments few">
                            {moments.into_iter().map(|m| {
                                let name = camera_name(&r, &m.camera);
                                view! { <MomentPic m=m name=name tz=tz.clone() day=r.day.clone() /> }
                            }).collect_view()}
                        </div>
                    })}
                    <div class="rc-actions">
                        {watch.map(|v| view! {
                            <button class="watch" on:click=move |_| { recaps.play.set_value(true); recaps.show(home, open.get_value()); }>
                                {format!("▶ Watch the video · {}", clock(v.secs))}
                            </button>
                        })}
                        <button class="secondary see" on:click=move |_| recaps.show(home, open.get_value())>"See the day"</button>
                    </div>
                </section>
            }
        })
    }
}

/// The best `n` moments for a small space: one per camera first (as the server chose them), in
/// time order.
fn top(r: &DayRecap, n: usize) -> Vec<Moment> {
    if r.moments.len() <= n {
        return r.moments.clone();
    }
    let mut out: Vec<Moment> = vec![];
    for m in &r.moments {
        if out.len() < n && !out.iter().any(|o| o.camera == m.camera) {
            out.push(m.clone());
        }
    }
    for m in &r.moments {
        if out.len() < n && !out.iter().any(|o| o.period == m.period && o.camera == m.camera) {
            out.push(m.clone());
        }
    }
    out.sort_by_key(|m| m.start);
    out
}

/// What the Day page shows below its day bar.
#[derive(Clone)]
enum Load {
    Loading,
    Ready(Option<DayRecap>),
    Failed(String),
}

/// The Day page: one home's day, all its cameras.
#[component]
pub(super) fn DayPage(home: HomeCtx, day: Signal<String>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let recaps = expect_context::<Recaps>();
    let load = RwSignal::new(Load::Loading);
    let gen_ = StoredValue::new(0u32);
    let fetch = move || {
        let (d, site) = (day.get_untracked(), home.site.with_untracked(|s| s.id.clone()));
        gen_.update_value(|g| *g += 1);
        let mine = gen_.get_value();
        load.set(Load::Loading);
        spawn_local(async move {
            let r = read(ctx, site, d).await;
            if gen_.try_get_value() == Some(mine) {
                load.try_set(match r {
                    Ok(r) => Load::Ready(r),
                    Err(e) => Load::Failed(e),
                });
            }
        });
    };
    Effect::new(move |_| {
        day.track();
        ctx.connects.track();
        fetch();
    });
    // the home's time zone, read where needed (closures stay Copy)
    let tz = move || home.site.with_untracked(|s| s.tz.clone());
    let today = Memo::new(move |_| midnight(ctx.now.get(), &tz()));
    let ms = Memo::new(move |_| day_ms(&day.get(), &tz()).unwrap_or(0));
    let latest = Memo::new(move |_| midnight(today.get() - DAY / 2, &tz()));
    let earliest = Memo::new(move |_| midnight(today.get() - KEEP_DAYS * DAY + DAY / 2, &tz()));
    let step = move |back: bool| {
        let d = ms.get_untracked();
        let to = midnight(if back { d - DAY / 2 } else { d + DAY + DAY / 2 }, &tz());
        recaps.go(stamp(to.clamp(earliest.get_untracked(), latest.get_untracked()), &tz(), false));
    };
    let input = NodeRef::<leptos::html::Input>::new();
    let pick = move |_| {
        if let Some(i) = input.get_untracked()
            && !util::call(&i, "showPicker", &JsValue::UNDEFINED)
        {
            let _ = i.focus();
            i.click();
        }
    };
    let chosen = move |e: leptos::ev::Event| {
        let v = event_target_value(&e);
        if parse_day(&v).is_some() {
            recaps.go(v);
        }
    };
    let title = move || day_label(ms.get(), &tz(), ctx.now.get(), false);
    let first = move || ms.get() <= earliest.get();
    let last = move || ms.get() >= latest.get();
    let back = move |_| recaps.back();
    view! {
        <section class="dayrecap">
            <div class="cv-head">
                <div class="r1">
                    <button class="quiet back" on:click=back>"‹ Cameras"</button>
                </div>
                <div class="r2">
                    <h1 id="recap-title" tabindex="-1">{title}</h1>
                    <p class="hint">{move || format!("The day at {}", home.site.with(|s| s.name.clone()))}</p>
                </div>
            </div>
            <div class="daybar">
                <button class="secondary sq" aria-label="Previous day" disabled=first on:click=move |_| step(true)>"‹"</button>
                <button class="secondary daylabel" on:click=pick>
                    {move || day_label(ms.get(), &tz(), ctx.now.get(), true)}
                    <span aria-hidden="true">" ▾"</span>
                </button>
                <input type="date" class="datepick" tabindex="-1" aria-hidden="true" node_ref=input
                    min=move || stamp(earliest.get(), &tz(), false) max=move || stamp(latest.get(), &tz(), false) prop:value=move || day.get() on:change=chosen />
                <button class="secondary sq" aria-label="Next day" disabled=last on:click=move |_| step(false)>"›"</button>
            </div>
            {move || match load.get() {
                Load::Loading => view! { <p class="hint rc-wait">"Loading the day…"</p> }.into_any(),
                Load::Failed(e) => view! {
                    <div class="notice warn"><div class="text"><p class="l1">"Couldn't load this day."</p>" "<p class="l2">{e}</p></div>
                    <button class="quiet" on:click=move |_| fetch()>"Try again"</button></div>
                }.into_any(),
                Load::Ready(None) => view! { <div class="empty"><h2>"No summary for this day"</h2><p>"There's one for each day a camera recorded, for the last 30 days."</p></div> }.into_any(),
                Load::Ready(Some(r)) => day_view(&r, &tz(), &home.site.with_untracked(|s| s.name.clone())).into_any(),
            }}
        </section>
    }
}

/// "0:43"
fn clock(secs: u32) -> String {
    format!("{}:{:02}", secs / 60, secs % 60)
}

/// What to do once the video is here.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Then {
    Play,
    Share,
    Save,
}

/// The day as one short video: play it, share it, save it. It's fetched when first needed.
#[component]
fn DayFilm(v: DayVideo, home: String, day: String, label: String) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let recaps = expect_context::<Recaps>();
    let url = RwSignal::new(None::<String>);
    let file = StoredValue::new_local(None::<JsValue>);
    let playing = RwSignal::new(false);
    let busy = RwSignal::new(false);
    // (what it says, it's a problem)
    let line = RwSignal::new(None::<(String, bool)>);
    // the file is here: Share opens the share sheet at once (browsers allow it only right after a tap)
    let ready = RwSignal::new(false);
    let poster = RwSignal::new(None::<String>);
    let gone = StoredValue::new(false);
    on_cleanup(move || {
        gone.set_value(true);
        if let Some(u) = url.get_untracked() {
            let _ = web_sys::Url::revoke_object_url(&u);
        }
    });
    if let Some(h) = v.picture.clone() {
        spawn_local(async move {
            let Some(c) = ctx.client.get_untracked() else { return };
            if let Some(u) = ctx.pics.url(&c, &h).await {
                poster.try_set(Some(u));
            }
        });
    }
    let name = util::file_name(&home, &day, "mp4");
    let (name, hash) = (StoredValue::new(name), StoredValue::new(v.hash));
    let done = move |then: Then| match then {
        Then::Play => playing.set(true),
        Then::Share => line.set(Some(("Ready. Tap Share now.".into(), false))),
        Then::Save => {
            if let Some(u) = url.get_untracked() {
                util::save(&u, &name.get_value());
                line.set(Some(("✓ Saved to your downloads.".into(), false)));
            }
        }
    };
    // fetch it once, then go on
    let start = move |then: Then| {
        if busy.get_untracked() {
            return;
        }
        if url.with_untracked(Option::is_some) {
            done(then);
            return;
        }
        busy.set(true);
        line.set(Some(("Getting the video…".into(), false)));
        spawn_local(async move {
            let got = async {
                let c = ctx.client.get_untracked().ok_or("disconnected")?;
                let bytes = c.fetch(&hash.get_value()).await?;
                let u = blob_url(&bytes, "video/mp4").ok_or("the file couldn't be made")?;
                Ok::<_, String>((u, util::file(&bytes, &name.get_value(), "video/mp4")))
            }
            .await;
            // the page closed meanwhile
            if gone.try_get_value() != Some(false) {
                if let Ok((u, _)) = got {
                    let _ = web_sys::Url::revoke_object_url(&u);
                }
                return;
            }
            busy.set(false);
            match got {
                Ok((u, f)) => {
                    line.set(None);
                    ready.set(f.is_some());
                    file.set_value(f);
                    url.set(Some(u));
                    done(then);
                }
                Err(e) => line.set(Some((format!("Couldn't get the video: {e}. Try again."), true))),
            }
        });
    };
    let title = StoredValue::new(format!("{home} · {label}"));
    let share = move |_| {
        let Some(f) = file.get_value() else { return start(Then::Share) };
        spawn_local(async move {
            match util::share(&[f], &title.get_value()).await {
                Err(e) if !e.contains("Abort") => line.try_set(Some((format!("Couldn't share it: {e}. Save it instead."), true))),
                _ => line.try_set(None),
            };
        });
    };
    let can_share = util::file(&[], "v.mp4", "video/mp4").is_some_and(|f| util::can_share(&[f]));
    if recaps.play.get_value() {
        recaps.play.set_value(false);
        start(Then::Play);
    }
    let len = clock(v.secs);
    view! {
        <div class="dayfilm">
            <div class="screen">
                {move || match url.get().filter(|_| playing.get()) {
                    // no sound in it: muted lets it start by itself
                    Some(u) => view! { <video src=u controls=true autoplay=true muted=true playsinline=true aria-label="The day's video"></video> }.into_any(),
                    None => view! {
                        <button class="poster" on:click=move |_| start(Then::Play) disabled=move || busy.get() aria-label=format!("Play the day's video, {len}")>
                            {move || poster.get().map(|u| view! { <img src=u alt="" /> })}
                            <span class="go" aria-hidden="true">"▶"</span>
                            <span class="len" aria-hidden="true">{len.clone()}</span>
                        </button>
                    }.into_any(),
                }}
            </div>
            <div class="rc-actions">
                {can_share.then(|| view! {
                    <button on:click=share disabled=move || busy.get()>{move || if ready.get() { "Share now" } else { "Share" }}</button>
                })}
                <button class="secondary" on:click=move |_| start(Then::Save) disabled=move || busy.get()>"Save video"</button>
                <p class="hint" class:bad=move || line.get().is_some_and(|l| l.1) role="status">{move || line.get().map(|l| l.0)}</p>
            </div>
        </div>
    }
}

fn day_view(r: &DayRecap, tz: &str, home: &str) -> impl IntoView + use<> {
    let checks = checks(r, tz);
    let moments: Vec<(Moment, String)> = r.moments.iter().map(|m| (m.clone(), camera_name(r, &m.camera))).collect();
    let film = r.video.clone().map(|v| view! { <DayFilm v=v home=home.to_string() day=r.day.clone() label=day_label(r.start, tz, util::now_ms(), true) /> });
    let (tz, day, start) = (tz.to_string(), r.day.clone(), r.start);
    view! {
        <p class="rc-line big">{line(r, &tz)}</p>
        {film}
        {(!checks.is_empty()).then(|| view! {
            <ul class="rc-checks">{checks.into_iter().map(|c| view! { <li><span class="dot warn" aria-hidden="true"></span>{c}</li> }).collect_view()}</ul>
        })}
        {(!moments.is_empty()).then(|| view! {
            <h2>"Best moments"</h2>
            <div class="moments">
                {moments.into_iter().map(|(m, name)| view! { <MomentPic m=m name=name tz=tz.clone() day=day.clone() /> }).collect_view()}
            </div>
        })}
        <h2>"Cameras"</h2>
        <ul class="rc-cams">
            {r.cameras.iter().cloned().map(|c| {
                let what = if c.videos == 0 { "No movement".to_string() } else { format!("{} · {} with movement", videos(c.videos), moving_words(c.moving_ms)) };
                view! {
                    <li>
                        <div class="rc-cam-head"><span class="name">{c.name.clone()}</span><span class="hint">{what}</span></div>
                        <Strip c=c start=start tz=tz.clone() />
                    </li>
                }
            }).collect_view()}
        </ul>
    }
}
