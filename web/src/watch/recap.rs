//! The home's day recap, as our server sums it up: the "Yesterday" card on the overview and the
//! Day page (`#recap=2026-12-19&home=<site>`). Shown only where the server has one: the home
//! computer's own page has none, and shows nothing (no teaser, no upsell).

use leptos::prelude::*;
use leptos::task::spawn_local;
use proto::{CameraDay, DayRecap, DayVideo, Moment, Ms, Period, Query, days_from_civil};
use wasm_bindgen::{JsCast, JsValue};

use super::playbar::PlayBar;
use super::time::{DAY, day_label, hm, length, midnight, recap_file, stamp, tick};
use super::view::{middle, want_video};
use super::{Ctx, HomeCtx, blob_url, focus_soon, hash, history_go, push_url, replace_url, saved};
use crate::cache;
use crate::util;

const HOUR: Ms = 3_600_000;
/// how far back the Day page goes (the server keeps recaps this long)
const KEEP_DAYS: Ms = 30;
/// videos of an hour shown at first
const HOUR_VIDEOS: usize = 12;

/// The hour tapped on a camera's chart: its videos show under it.
#[derive(Clone, PartialEq, Eq)]
struct Picked {
    day: String,
    camera: String,
    /// hours since the day's start
    hour: usize,
}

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
    /// kept while one of its videos plays, so back returns to it
    picked: RwSignal<Option<Picked>>,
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
        let r = Self { open: RwSignal::new(None), pushed: StoredValue::new(false), wanted: RwSignal::new(address()), play: StoredValue::new(false), picked: RwSignal::new(None) };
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
        self.picked.set(None);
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

/// No footage from the camera all day.
fn off_all_day(c: &CameraDay, r: &DayRecap) -> bool {
    c.videos == 0 && c.gaps.iter().any(|g| g[0] <= r.start + 60_000 && g[1] >= r.end - 60_000)
}

/// "a", "a and b", "a, b and c"
fn and(words: &[String]) -> String {
    match words {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// When cameras were off: "Kitchen was off 02:10–05:40.", then "Door and Yard were off all day."
fn off_lines(r: &DayRecap, tz: &str) -> Vec<String> {
    let (all_day, some): (Vec<&CameraDay>, Vec<&CameraDay>) = r.cameras.iter().filter(|c| !c.gaps.is_empty()).partition(|c| off_all_day(c, r));
    let mut out: Vec<String> = some
        .iter()
        .map(|c| {
            let spans: Vec<String> = c.gaps.iter().map(|g| span_words(*g, r, tz)).collect();
            format!("{} was off {}.", c.name, and(&spans))
        })
        .collect();
    if !all_day.is_empty() {
        let names: Vec<String> = all_day.iter().map(|c| c.name.clone()).collect();
        out.push(format!("{} {} off all day.", and(&names), if names.len() == 1 { "was" } else { "were" }));
    }
    out
}

pub(super) fn videos(n: u32) -> String {
    if n == 1 { "1 video".into() } else { format!("{n} videos") }
}

/// "14 videos · busiest 18:00–19:00", or the quiet day's words.
fn line(r: &DayRecap, tz: &str) -> String {
    let n = r.videos();
    if n == 0 {
        return if r.complete() { "A quiet day: no videos.".into() } else { "No videos.".into() };
    }
    r.busiest_hour().map_or_else(
        || videos(n),
        |h| {
            let at = r.start + h as Ms * HOUR;
            // the hours stay on one line
            format!("{} · busiest {}\u{2060}–\u{2060}{}", videos(n), hm(at, tz), hm(at + HOUR, tz))
        },
    )
}

/// "3 min", "1 h 12 min", "1 h", "40 s"
fn moving_words(ms: Ms) -> String {
    let s = ms / 1000;
    match s {
        ..60 => format!("{s}\u{a0}s"),
        60..3600 => format!("{}\u{a0}min", s / 60),
        _ if s / 60 % 60 == 0 => format!("{}\u{a0}h", s / 3600),
        _ => format!("{}\u{a0}h {}\u{a0}min", s / 3600, s / 60 % 60),
    }
}

fn camera_name(r: &DayRecap, id: &str) -> String {
    r.cameras.iter().find(|c| c.camera == id).map_or_else(|| id.to_string(), |c| c.name.clone())
}

/// A picture's address, once it's here: empty when there is none.
fn picture(hash: String) -> RwSignal<Option<String>> {
    let ctx = expect_context::<Ctx>();
    let src = RwSignal::new(hash.is_empty().then(String::new));
    // the page may show before it's connected: then once it is
    Effect::new(move |_| {
        ctx.connects.track();
        let Some(c) = ctx.client.get_untracked().filter(|_| src.with_untracked(Option::is_none)) else { return };
        let hash = hash.clone();
        spawn_local(async move {
            let u = ctx.pics.url(&c, &hash).await;
            src.try_set(Some(u.unwrap_or_default()));
        });
    });
    src
}

/// It pulses until the picture is here.
fn shown(src: RwSignal<Option<String>>) -> Option<String> {
    src.get().filter(|u| !u.is_empty())
}

/// A moment's picture, cropped around what moved, with its time and `what`; it opens that video.
#[component]
fn MomentPic(m: Moment, what: String, tz: String, day: String) -> impl IntoView {
    let src = picture(m.picture);
    let [x, y, w, h] = m.crop.map(|v| f64::from(v.max(0.01)));
    let style = format!("width:{:.3}%;height:{:.3}%;left:{:.3}%;top:{:.3}%", 100.0 / w, 100.0 / h, -100.0 * x / w, -100.0 * y / h);
    let label = format!("{} · {what}", hm(m.start, &tz));
    let (camera, period) = (m.camera, m.period);
    let open = move |_| {
        want_video(&camera, &period);
        // the camera's view, on that day, playing it; back returns here
        let _ = util::window().location().set_hash(&format!("camera={camera}&day={day}"));
    };
    view! {
        <button class="moment" on:click=open aria-label=format!("Play the video of {label}")>
            <span class="pic" class:sk=move || src.with(Option::is_none)>
                {move || shown(src).map(|u| view! { <img src=u alt="" style=style.clone() /> })}
            </span>
            <span class="label">{label.clone()}</span>
        </button>
    }
}

/// How bright an hour is on the chart, by its time with movement: 0 (no videos) to 4. The same
/// steps for every camera, so their days compare.
const fn level(ms: Ms) -> u8 {
    match ms {
        ..=0 => 0,
        1..60_000 => 1,
        60_000..300_000 => 2,
        300_000..900_000 => 3,
        _ => 4,
    }
}

/// What the chart's cells mean.
#[component]
fn Legend(off: bool) -> impl IntoView {
    view! {
        <p class="hint">"Tap an hour to see its videos."</p>
        <ul class="legend">
            <li>"Quiet"{(0..=4).map(|l| view! { <i class=format!("cell l{l}")></i> }).collect_view()}"Busy"</li>
            {off.then(|| view! { <li><i class="cell off"></i>"Camera off"</li> })}
        </ul>
    }
}

/// A camera's day, hour by hour: brighter for more, a thin line where it was off. An hour opens
/// its videos under the chart.
#[component]
fn Strip(c: CameraDay, site: String, day: String, start: Ms, tz: String) -> impl IntoView {
    let recaps = expect_context::<Recaps>();
    let n = c.hours.len().max(1);
    let (camera, key) = (c.camera.clone(), day.clone());
    let picked = Memo::new(move |_| recaps.picked.with(|p| p.as_ref().filter(|p| p.day == key && p.camera == camera).map(|p| p.hour)));
    let (camera, key) = (c.camera.clone(), day.clone());
    let pick = Callback::new(move |hour: Option<usize>| recaps.picked.set(hour.map(|hour| Picked { day: key.clone(), camera: camera.clone(), hour })));
    // one hour takes the Tab key, the arrows go to the others
    let tab = RwSignal::new(picked.get_untracked().or_else(|| c.hours.iter().position(|m| *m > 0)).unwrap_or(0));
    let keys = move |e: leptos::ev::KeyboardEvent| {
        let Some(el) = e.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) else { return };
        let to = match e.key().as_str() {
            "ArrowLeft" => el.previous_element_sibling(),
            "ArrowRight" => el.next_element_sibling(),
            _ => return,
        };
        e.prevent_default();
        if let Some(to) = to.and_then(|t| t.dyn_into::<web_sys::HtmlElement>().ok()) {
            let _ = to.focus();
        }
    };
    let cells = c
        .hours
        .iter()
        .enumerate()
        .map(|(h, m)| {
            let (h0, h1) = (start + h as Ms * HOUR, start + (h as Ms + 1) * HOUR);
            // off for most of the hour, and nothing to show from the rest
            let off = *m == 0 && c.gaps.iter().map(|g| (g[1].min(h1) - g[0].max(h0)).max(0)).sum::<Ms>() > HOUR / 2;
            let what = if off {
                "camera off".into()
            } else if *m == 0 {
                "no videos".into()
            } else {
                format!("{} of video", moving_words(*m))
            };
            let on = move || picked.get() == Some(h);
            view! {
                <button class="bare" aria-label=format!("{}, {what}", hm(h0, &tz)) aria-expanded=move || on().to_string() tabindex=move || if tab.get() == h { 0 } else { -1 }
                    on:focus=move |_| tab.set(h) on:click=move |_| pick.run((!on()).then_some(h))>
                    <i class=if off { "cell off".into() } else { format!("cell l{}", level(*m)) }></i>
                </button>
            }
        })
        .collect_view();
    let ticks = (0..c.hours.len()).step_by(6).map(|h| view! { <span style=format!("left:{:.2}%", 100.0 * h as f64 / n as f64)>{tick(start + h as Ms * HOUR, &tz)}</span> }).collect_view();
    let label = format!("{}, hour by hour", c.name);
    let parts = StoredValue::new((c, site, day, tz));
    view! {
        <div class="strip">
            <div class="cells" role="group" aria-label=label style=format!("grid-template-columns:repeat({n},1fr)") on:keydown=keys>{cells}</div>
            <div class="ticks" aria-hidden="true">
                {ticks}
            </div>
        </div>
        <Show when=move || picked.with(Option::is_some)>
            {
                let (c, site, day, tz) = parts.get_value();
                view! { <HourVideos c=c site=site day=day start=start tz=tz hour=Signal::derive(move || picked.get().unwrap_or(0)) pick=pick /> }
            }
        </Show>
    }
}

/// One hour's videos from a camera, with the hours before and after that have some.
#[component]
fn HourVideos(c: CameraDay, site: String, day: String, start: Ms, tz: String, hour: Signal<usize>, pick: Callback<Option<usize>>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    // the camera's whole day, read once
    let all = RwSignal::new(None::<Result<Vec<Period>, String>>);
    let end = start + c.hours.len() as Ms * HOUR;
    let query = StoredValue::new((site, c.camera.clone()));
    let fetch = move || {
        // those the recap counts
        let counted = move |mut v: Vec<Period>| {
            v.retain(|p| p.start >= start && !p.open && (p.kind == "motion" || p.kind == "large"));
            v.sort_by_key(|p| p.start);
            v
        };
        let (site, camera) = query.get_value();
        let key = cache::videos(&site, &camera, start);
        let kept = cache::get(&key).map(|(_, v)| counted(v));
        let had = kept.is_some();
        all.set(kept.map(Ok));
        spawn_local(async move {
            let got = async {
                let c = ctx.client_soon().await.ok_or("disconnected")?;
                let v = c.query::<Vec<Period>>(Query::Periods { site, camera, from: start, to: end }).await?;
                cache::put(&key, &v);
                Ok(counted(v))
            }
            .await;
            // what shows stays, unless there's something new to say
            if !had || got.as_ref().is_ok_and(|v| all.with_untracked(|a| a.as_ref().is_none_or(|a| a.as_ref() != Ok(v)))) {
                all.try_set(Some(got));
            }
        });
    };
    fetch();
    let more = RwSignal::new(false);
    Effect::new(move |_| {
        hour.track();
        more.set(false);
    });
    // coming back from one of its videos: the page starts at its top, this is far down
    let el = NodeRef::<leptos::html::Section>::new();
    Effect::new(move |_| {
        if all.with(Option::is_some) {
            let show = move || {
                let Some(e) = el.try_get_untracked().flatten() else { return };
                if e.get_bounding_client_rect().top() > util::window().inner_height().ok().and_then(|h| h.as_f64()).unwrap_or(0.0)
                    && let Some(camera) = e.parent_element()
                {
                    camera.scroll_into_view();
                }
            };
            // a frame later: the camera's view that closes puts the page where it was first
            request_animation_frame(move || request_animation_frame(show));
        }
    });
    // the hour's start and end
    let span = move || (start + hour.get() as Ms * HOUR, start + (hour.get() as Ms + 1) * HOUR);
    let (hours, gaps, name) = (StoredValue::new(c.hours), StoredValue::new(c.gaps), StoredValue::new(c.name));
    let (tz, day) = (StoredValue::new(tz), StoredValue::new(day));
    let at = move |ms: Ms| tz.with_value(|tz| hm(ms, tz));
    let before = move || hours.with_value(|v| (0..hour.get()).rev().find(|h| v[*h] > 0));
    let after = move || hours.with_value(|v| (hour.get() + 1..v.len()).find(|h| v[*h] > 0));
    let shown = Memo::new(move |_| {
        let (h0, h1) = span();
        all.with(|a| a.as_ref().and_then(|a| a.as_ref().ok()).map(|v| v.iter().filter(|p| p.start < h1 && p.end > h0).cloned().collect::<Vec<_>>()))
    });
    let title = move || {
        let (h0, h1) = span();
        format!("{}–{}", at(h0), at(h1))
    };
    let count = move || shown.with(|s| s.as_ref().filter(|s| !s.is_empty()).map(|s| videos(s.len() as u32)));
    let empty = move || {
        let (h0, h1) = span();
        let gap = gaps.with_value(|g| g.iter().find(|g| g[0] < h1 && g[1] > h0).copied());
        match gap {
            _ if hours.with_value(|v| v.get(hour.get()).is_some_and(|m| *m > 0)) => "This hour's videos were deleted, to make room or by the owner.".to_string(),
            Some(g) => format!("The camera was off {}–{}.", at(g[0]), at(g[1])),
            None => "No videos in this hour.".into(),
        }
    };
    let list = move || match all.get() {
        None => view! { <div class="moments" role="status" aria-label="Loading…">{waiting_pics(4)}</div> }.into_any(),
        Some(Err(e)) => view! {
            <div class="notice warn"><div class="text"><p class="l1">"Couldn't load the videos."</p>" "<p class="l2">{e}</p></div>
            <button class="quiet" on:click=move |_| fetch()>"Try again"</button></div>
        }
        .into_any(),
        Some(Ok(_)) => {
            let v = shown.get().unwrap_or_default();
            if v.is_empty() {
                return view! { <p class="hint">{empty()}</p> }.into_any();
            }
            let left = if more.get() { 0 } else { v.len().saturating_sub(HOUR_VIDEOS) };
            let n = v.len() - left;
            view! {
                <div class="moments">
                    {v.into_iter().take(n).map(|p| {
                        let (w, h) = middle(&p);
                        let what = length(((p.end - p.start) / 1000).max(1), false);
                        let m = Moment { camera: p.camera, period: p.id, start: p.start, end: p.end, picture: p.picture.unwrap_or_default(), crop: [(1.0 - w) / 2.0, (1.0 - h) / 2.0, w, h] };
                        view! { <MomentPic m=m what=what tz=tz.get_value() day=day.get_value() /> }
                    }).collect_view()}
                </div>
                {(left > 0).then(|| view! { <button class="quiet more" on:click=move |_| more.set(true)>{format!("Show {left} more")}</button> })}
            }
            .into_any()
        }
    };
    view! {
        <section class="rc-hour" node_ref=el aria-label=move || format!("{}, {}", name.get_value(), title())>
            <div class="rh-head">
                <button class="secondary sq" aria-label="Earlier hour with videos" disabled=move || before().is_none() on:click=move |_| pick.run(before())>"‹"</button>
                <p class="rh-title" aria-live="polite"><b>{title}</b>" "<span class="hint">{count}</span></p>
                <button class="secondary sq" aria-label="Later hour with videos" disabled=move || after().is_none() on:click=move |_| pick.run(after())>"›"</button>
                <button class="quiet" on:click=move |_| pick.run(None)>"Close"</button>
            </div>
            {list}
        </section>
    }
}

/// Placeholders the size of `n` pictures and their labels.
fn waiting_pics(n: usize) -> impl IntoView {
    (0..n).map(|_| view! { <div class="moment" aria-hidden="true"><span class="pic sk"></span><span class="label">"\u{a0}"</span></div> }).collect_view()
}

/// Ask the server for a home's day; `None` when it has none (or isn't a server).
async fn read(ctx: Ctx, site: String, day: String) -> Result<Option<DayRecap>, String> {
    let c = ctx.client_soon().await.ok_or("disconnected")?;
    let key = cache::recap(&site, &day);
    let r = c.query::<Option<DayRecap>>(Query::DayRecap { site, day }).await?;
    if r.is_some() {
        cache::put(&key, &r);
    }
    Ok(r)
}

/// The recap this browser saw last time.
fn kept(site: &str, day: &str) -> Option<DayRecap> {
    cache::get::<Option<DayRecap>>(&cache::recap(site, day))?.1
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
    // this home has recaps, and yesterday's isn't here yet: its place is held
    let waits = RwSignal::new(false);
    Effect::new(move |_| {
        let (day, site) = (yesterday.get(), site());
        if recap.with_untracked(|r| r.as_ref().is_none_or(|r| r.day != day)) {
            let had = kept(&site, &day);
            waits.set(had.is_none() && cache::get::<bool>(&format!("recaps:{site}")).is_some());
            recap.set(had);
        }
        if !ctx.connected.get() {
            return;
        }
        ctx.connects.track();
        spawn_local(async move {
            let r = read(ctx, site.clone(), day).await;
            waits.try_set(false);
            if let Ok(r) = r {
                if r.is_some() {
                    cache::put(&format!("recaps:{site}"), &true);
                }
                // the same as shown stays as it is
                if recap.try_with_untracked(|was| *was != r) == Some(true) {
                    recap.set(r);
                }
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
        if waits.get() {
            return Some(
                view! {
                    <div class="recap-card" aria-hidden="true">
                        <span class="rc-pic sk"></span>
                        <div class="rc-head"><i class="sk sk-line"></i><i class="sk sk-line short"></i></div>
                        <div class="rc-actions"><i class="sk sk-btn"></i></div>
                    </div>
                }
                .into_any(),
            );
        }
        recap.get().map(|r| {
            let tz = tz();
            let (open, title) = (StoredValue::new(r.day.clone()), format!("rc-{}", r.site));
            let watch = move |_| {
                recaps.play.set_value(true);
                recaps.show(home, open.get_value());
            };
            let line = line(&r, &tz);
            let (secs, picture) = (r.video.as_ref().map(|v| clock(v.secs)), r.video.and_then(|v| v.picture));
            view! {
                <section class="recap-card" aria-labelledby=title>
                    // the button below does the same: one stop for the keyboard and screen readers
                    {picture.zip(secs.clone()).map(|(h, len)| view! {
                        <button class="bare rc-pic" tabindex="-1" aria-hidden="true" on:click=watch><Collage hash=h /><span class="go">"▶"</span><span class="len">{len}</span></button>
                    })}
                    <div class="rc-head">
                        <h2 id=title.clone()>"Yesterday's recap"</h2>
                        <p class="rc-line">{line}</p>
                    </div>
                    <div class="rc-actions">
                        {secs.is_some().then(|| view! { <button class="watch" on:click=watch>"Watch the recap"</button> })}
                        <button class="secondary see" on:click=move |_| recaps.show(home, open.get_value())>"See the day"</button>
                    </div>
                </section>
            }
            .into_any()
        })
    }
}

/// The day's best moments in one picture.
#[component]
fn Collage(hash: String) -> impl IntoView {
    let src = picture(hash);
    view! {
        <span class="collage" class:sk=move || src.with(Option::is_none)>{move || shown(src).map(|u| view! { <img src=u alt="" /> })}</span>
    }
}

/// What the Day page shows below its day bar.
#[derive(Clone, PartialEq)]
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
        let had = kept(&site, &d);
        // what shows stays when it's the same: a reconnect doesn't redraw the page
        let set = move |to: Load| {
            if load.try_with_untracked(|l| *l != to) == Some(true) {
                load.set(to);
            }
        };
        let seen = had.is_some();
        set(had.map_or(Load::Loading, |r| Load::Ready(Some(r))));
        spawn_local(async move {
            let r = read(ctx, site, d).await;
            if gen_.try_get_value() == Some(mine) {
                match r {
                    Ok(r) => set(Load::Ready(r)),
                    Err(_) if seen => {}
                    Err(e) => set(Load::Failed(e)),
                }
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
                Load::Loading => view! {
                    <div class="rc-wait" role="status" aria-label="Loading the recap…">
                        <i class="sk sk-line"></i>
                        <div class="dayfilm"><div class="screen sk"></div></div>
                        <div class="moments">{waiting_pics(4)}</div>
                    </div>
                }.into_any(),
                Load::Failed(e) => view! {
                    <div class="notice warn"><div class="text"><p class="l1">"Couldn't load this day."</p>" "<p class="l2">{e}</p></div>
                    <button class="quiet" on:click=move |_| fetch()>"Try again"</button></div>
                }.into_any(),
                Load::Ready(None) => view! { <div class="empty"><h2>"No recap for this day"</h2><p>"There's one for each day a camera recorded, for the last 30 days."</p></div> }.into_any(),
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
fn DayFilm(v: DayVideo, home: String, r: DayRecap, tz: String) -> impl IntoView {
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
    let poster = StoredValue::new(v.picture);
    let gone = StoredValue::new(false);
    on_cleanup(move || {
        gone.set_value(true);
        if let Some(u) = url.get_untracked() {
            let _ = web_sys::Url::revoke_object_url(&u);
        }
    });
    let label = day_label(r.start, &tz, util::now_ms(), true);
    let title = StoredValue::new(format!("{home} · {label}"));
    let (name, hash) = (StoredValue::new(recap_file(&home, r.start, &tz, "mp4")), StoredValue::new(v.hash));
    let about = StoredValue::new((r, home, tz));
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
        line.set(Some(("Getting the recap…".into(), false)));
        spawn_local(async move {
            let got = async {
                let c = ctx.client_soon().await.ok_or("disconnected")?;
                let bytes = c.fetch(&hash.get_value()).await?;
                let bytes = about.with_value(|(r, home, tz)| saved::day_recap(bytes, r, home, tz));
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
                Err(e) => line.set(Some((format!("Couldn't get the recap: {e}. Try again."), true))),
            }
        });
    };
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
    let (video, screen, secs) = (NodeRef::<leptos::html::Video>::new(), NodeRef::<leptos::html::Div>::new(), f64::from(v.secs));
    view! {
        <div class="dayfilm">
            <div class="screen" node_ref=screen>
                {move || match url.get().filter(|_| playing.get()) {
                    // no sound in it: muted lets it start by itself
                    Some(u) => view! {
                        <video node_ref=video src=u autoplay=true muted=true playsinline=true aria-label="The day's recap"></video>
                        <PlayBar video=video whole=screen len=Signal::stored(Some(secs)) quiet=Signal::stored(false) />
                    }.into_any(),
                    None => view! {
                        <button class="poster" on:click=move |_| start(Then::Play) disabled=move || busy.get() aria-label=format!("Play the recap, {len}")>
                            {poster.get_value().map(|h| view! { <Collage hash=h /> })}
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
                <button class="secondary" on:click=move |_| start(Then::Save) disabled=move || busy.get()>"Save recap"</button>
                <p class="hint" class:bad=move || line.get().is_some_and(|l| l.1) role="status">{move || line.get().map(|l| l.0)}</p>
            </div>
        </div>
    }
}

fn day_view(r: &DayRecap, tz: &str, home: &str) -> impl IntoView + use<> {
    let moments: Vec<(Moment, String)> = r.moments.iter().map(|m| (m.clone(), camera_name(r, &m.camera))).collect();
    let film = r.video.clone().map(|v| view! { <DayFilm v=v home=home.to_string() r=r.clone() tz=tz.to_string() /> });
    // one off all day has nothing to show: only the line at the end names it
    let cameras: Vec<CameraDay> = r.cameras.iter().filter(|c| !off_all_day(c, r)).cloned().collect();
    let (any, off) = (!cameras.is_empty(), cameras.iter().any(|c| !c.gaps.is_empty()));
    let notes = off_lines(r, tz);
    let line = r.most_active().map_or_else(|| line(r, tz), |c| format!("{} · {} most active", line(r, tz), c.name));
    let (tz, day, site, start) = (tz.to_string(), r.day.clone(), r.site.clone(), r.start);
    view! {
        <p class="rc-line big">{line}</p>
        {film}
        {(!moments.is_empty()).then(|| view! {
            <h2>"Best moments"</h2>
            <div class="moments">
                {moments.into_iter().map(|(m, name)| view! { <MomentPic m=m what=name tz=tz.clone() day=day.clone() /> }).collect_view()}
            </div>
        })}
        <h2>"Cameras"</h2>
        {any.then(|| view! { <Legend off=off /> })}
        <ul class="rc-cams">
            {cameras.into_iter().map(|c| {
                let what = if c.videos == 0 { "No videos".to_string() } else { format!("{} · {}", videos(c.videos), moving_words(c.moving_ms)) };
                view! {
                    <li>
                        <div class="rc-cam-head"><span class="name">{c.name.clone()}</span><span class="hint">{what}</span></div>
                        <Strip c=c site=site.clone() day=day.clone() start=start tz=tz.clone() />
                    </li>
                }
            }).collect_view()}
        </ul>
        {notes.into_iter().map(|n| view! { <p class="hint rc-off">{n}</p> }).collect_view()}
    }
}
