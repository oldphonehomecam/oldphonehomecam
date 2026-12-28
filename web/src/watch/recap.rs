//! A day of a home on its own page (`#recap=2026-12-19&home=<home>`): its videos as anywhere (day.rs),
//! and over them, on a finished day of a home our server sums up, the day in a short film and a few
//! moments. A home without one shows nothing in its place (no teaser, no upsell).

use crate::locales::{fill, w};

use domain::{CameraRecap, DayRecap, DayVideo, Moment, Ms};
use leptos::prelude::*;
use leptos::task::spawn_local;
use protocol::Query;
use wasm_bindgen::JsValue;

use super::day::{Chips, DayStrip, DayVideos, Hours, Load, Vid, Videos, crop_style, day_ms, parse_day, videos};
use super::parts::{Header, and, day_title};
use super::playbar::PlayBar;
use super::time::{DAY, day_label, hm, length, midnight, recap_file, stamp};
use super::{Ctx, HomeCtx, Want, blob_url, focus_soon, hash, history_go, icon, push_url, replace_url, saved, watch_base_url};
use crate::cache;
use crate::layer::Layer;
use crate::util;

const HOUR: Ms = 3_600_000;

/// The day page over the first one: which home and day it shows, and the day an address asks for until
/// its home shows.
#[derive(Clone, Copy)]
pub(super) struct Recaps {
    pub open: RwSignal<Option<(HomeCtx, String)>>,
    /// only this camera's videos
    pub only: RwSignal<Option<String>>,
    /// opens a camera, or a video, over it
    pub opens: StoredValue<Option<Callback<(HomeCtx, Want)>>>,
    /// the page has a history entry this page pushed (Back closes it)
    pushed: StoredValue<bool>,
    /// (home, day, camera) from the address
    wanted: RwSignal<Option<Asked>>,
    /// play the day's film as soon as the page shows
    play: StoredValue<bool>,
    /// where the first page was
    scroll: StoredValue<f64>,
}

/// The day page's address: its home, day, and camera.
type Asked = (Option<String>, String, Option<String>);

pub(super) fn address() -> Option<Asked> {
    let (mut home, mut day, mut only) = (None, None, None);
    for part in hash().trim_start_matches('#').split('&') {
        match part.split_once('=') {
            Some(("recap", v)) if parse_day(v).is_some() => day = Some(v.to_string()),
            Some(("home", v)) if !v.is_empty() => home = Some(v.to_string()),
            Some(("only", v)) if !v.is_empty() => only = Some(v.to_string()),
            _ => {}
        }
    }
    Some((home, day?, only))
}

fn url(home_id: &str, day: &str, only: Option<&str>) -> String {
    format!("#recap={day}&home={home_id}{}", only.map_or_default(|c| format!("&only={c}")))
}

impl Recaps {
    pub(super) fn new() -> Self {
        let r = Self {
            open: RwSignal::new(None),
            only: RwSignal::new(None),
            opens: StoredValue::new(None),
            pushed: StoredValue::new(false),
            wanted: RwSignal::new(address()),
            play: StoredValue::new(false),
            scroll: StoredValue::new(0.0),
        };
        // back and forward: the page follows the address; under a camera's view it stays as it is
        let popped = window_event_listener(leptos::ev::popstate, move |_| match address() {
            None if super::address().is_some() => {}
            None => {
                if r.open.with_untracked(Option::is_some) {
                    r.open.set(None);
                    r.pushed.set_value(false);
                    let y = r.scroll.get_value();
                    request_animation_frame(move || util::window().scroll_to_with_x_and_y(0.0, y));
                    focus_soon("#page-title");
                }
            }
            Some((home, day, only)) => match r.open.get_untracked() {
                Some((h, was)) if home.as_ref().is_none_or(|s| h.info.with_untracked(|x| &x.id == s)) => {
                    if was != day {
                        r.open.set(Some((h, day)));
                    }
                    if r.only.get_untracked() != only {
                        r.only.set(only);
                    }
                }
                _ => {
                    r.pushed.set_value(true);
                    r.wanted.set(Some((home, day, only)));
                }
            },
        });
        on_cleanup(move || popped.remove());
        r
    }

    /// From a home's strip of days, or its recap line (`play`: the film too).
    pub(super) fn show(self, home: HomeCtx, day: String, play: bool) {
        self.scroll.set_value(util::window().scroll_y().unwrap_or(0.0));
        push_url(&url(&home.info.with_untracked(|s| s.id.clone()), &day, None));
        self.pushed.set_value(true);
        self.play.set_value(play);
        self.only.set(None);
        self.open.set(Some((home, day)));
        util::window().scroll_to_with_x_and_y(0.0, 0.0);
        focus_soon("#day-title");
    }

    /// Another day, or another camera, in place.
    fn go(self, day: String, only: Option<String>) {
        let Some((home, was)) = self.open.get_untracked() else { return };
        replace_url(&url(&home.info.with_untracked(|s| s.id.clone()), &day, only.as_deref()));
        self.only.set(only);
        if was != day {
            self.open.set(Some((home, day)));
        }
    }

    fn back(self) {
        if self.pushed.get_value() {
            history_go(-1);
        } else {
            replace_url(&watch_base_url());
            self.open.set(None);
            focus_soon("#page-title");
        }
    }
}

fn film_seconds(n: u32, one: &str, other: &str) -> String {
    fill(if crate::locales::lang().one(i64::from(n)) { one } else { other }, &[("n", &n)])
}

/// "02:10–05:40", "since 22:00", "all day".
fn span_words(g: [Ms; 2], r: &DayRecap, tz: &str) -> String {
    match (g[0] <= r.start + 60_000, g[1] >= r.end - 60_000) {
        (true, true) => w().recap.all_day.into(),
        (false, true) => fill(w().recap.from_, &[("time", &hm(g[0], tz))]),
        (true, false) => fill(w().recap.until, &[("time", &hm(g[1], tz))]),
        (false, false) => fill(w().recap.time_span, &[("start", &hm(g[0], tz)), ("end", &hm(g[1], tz))]),
    }
}

/// No footage from the camera all day.
fn off_all_day(c: &CameraRecap, r: &DayRecap) -> bool {
    c.videos == 0 && c.gaps.iter().any(|g| g[0] <= r.start + 60_000 && g[1] >= r.end - 60_000)
}

/// How long a camera was off that day, ms.
fn off_ms(c: &CameraRecap) -> Ms {
    c.gaps.iter().map(|g| g[1] - g[0]).sum()
}

/// "Bedroom was off 02:10–05:40.", "Kitchen was off all day."
fn off_line(c: &CameraRecap, r: &DayRecap, tz: &str) -> String {
    if off_all_day(c, r) {
        return fill(w().recap.was_off_all_day, &[("name", &c.name)]);
    }
    let spans: Vec<String> = c.gaps.iter().map(|g| span_words(*g, r, tz)).collect();
    fill(w().recap.was_off, &[("name", &c.name), ("value2", &and(&spans))])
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

/// One of the day's moments: its picture, cropped around what moved, its time and camera; it plays that
/// video.
#[component]
fn MomentPic(m: Moment, name: String, tz: String, open: Callback<Want>, day: String) -> impl IntoView {
    let src = picture(m.picture.clone());
    let style = crop_style(m.crop.map(f64::from));
    let time = hm(m.start, &tz);
    let secs = ((m.end - m.start) / 1000).max(1);
    let label = fill(w().recap.moment_label, &[("time", &time), ("name", &name), ("duration", &length(secs, true))]);
    let (camera, recording) = (m.camera.clone(), m.recording.clone());
    let click = move |_| open.run(Want { camera: camera.clone(), day: Some(day.clone()), video: Some(recording.clone()), all: true, settings: false, play: true });
    view! {
        <button class="bare vid" data-camera=m.camera data-id=m.recording on:click=click aria-label=label>
            <span class="pic"><span class="shot" class:sk=move || src.with(Option::is_none)>{move || shown(src).map(|u| view! { <img src=u alt="" style=style.clone() /> })}</span><span class="go">{icon::play()}</span></span>
            <span class="cap"><span class="when"><b>{time}</b></span><span translate="no">{name}</span></span>
        </button>
    }
}

/// Ask the server for a home's day; `None` when it has none (or isn't a server).
async fn read(ctx: Ctx, home_id: String, day: String) -> Result<Option<DayRecap>, String> {
    let c = ctx.client_soon().await.ok_or("disconnected")?;
    let key = cache::recap(&home_id, &day);
    let r = c.query::<Option<DayRecap>>(Query::DayRecap { home_id, day }).await?;
    if r.is_some() {
        cache::put(&key, &r);
    }
    Ok(r)
}

/// The recap this browser saw last time.
fn kept(home_id: &str, day: &str) -> Option<DayRecap> {
    cache::get::<Option<DayRecap>>(&cache::recap(home_id, day))?.1
}

/// The home's yesterday, summed up, when our server did: one line, until it was opened here. It also
/// opens the day page an address asks for, once its home shows.
#[component]
pub(super) fn RecapLine(home: HomeCtx) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let recaps = expect_context::<Recaps>();
    let home_id = move || home.info.with(|s| s.id.clone());
    let yesterday = Memo::new(move |_| {
        let tz = home.tz();
        stamp(midnight(midnight(ctx.now.get(), &tz) - DAY / 2, &tz), &tz, false)
    });
    let recap = RwSignal::new(None::<DayRecap>);
    let since = util::now_ms();
    Effect::new(move |_| {
        let (day, home_id) = (yesterday.get(), home_id());
        if recap.with_untracked(|r| r.as_ref().is_none_or(|r| r.day != day)) {
            recap.set(kept(&home_id, &day));
        }
        if !ctx.connected.get() {
            return;
        }
        ctx.connects.track();
        spawn_local(async move {
            let Ok(r) = read(ctx, home_id, day).await else { return };
            // one that comes late would move what is being read: it's there the next time
            let had = recap.try_with_untracked(Option::is_some) == Some(true);
            if (had || util::now_ms() - since < 2_500) && recap.try_with_untracked(|was| *was != r) == Some(true) {
                recap.set(r);
            }
        });
    });
    // the day page the address asked for
    Effect::new(move |_| {
        let Some((want, day, only)) = recaps.wanted.get() else { return };
        if want.as_ref().is_none_or(|w| *w == home_id()) {
            recaps.wanted.set(None);
            recaps.only.set(only);
            recaps.open.set(Some((home, day)));
        }
    });
    let opened = Memo::new(move |_| {
        recaps.open.track();
        util::local_get(&seen_key(&home_id())).is_some_and(|d| d >= yesterday.get())
    });
    move || {
        let r = recap.get().filter(|_| !opened.get())?;
        let day = r.day.clone();
        let (film, n) = (r.video, r.cameras.iter().map(|c| c.videos as usize).sum::<usize>());
        let has_film = film.is_some() && !ctx.quota_hit.get();
        let words = film
            .as_ref()
            .filter(|_| has_film)
            .map_or_else(|| fill(w().recap.yesterday, &[("value", &videos(n, true))]), |f| film_seconds(f.secs, w().recap.yesterday_seconds_one, w().recap.yesterday_seconds_other));
        let picture = film.and_then(|f| f.picture).or_else(|| r.moments.first().map(|m| m.picture.clone()));
        Some(view! {
            <button type="button" class="bare recapline" on:click=move |_| recaps.show(home, day.clone(), has_film)>
                <span class="pic">{picture.map(|h| view! { <Collage hash=h /> })}{has_film.then(|| view! { <span class="go">{icon::play()}</span> })}</span>
                <span class="t">{words}</span>
                <span class="go">{icon::next()}</span>
            </button>
        })
    }
}

/// The last finished day whose page was opened in this browser, by home.
fn seen_key(home_id: &str) -> String {
    format!("hc_recap:{home_id}")
}

/// The day's best moments in one picture.
#[component]
fn Collage(hash: String) -> impl IntoView {
    let src = picture(hash);
    view! {
        <span class="collage" class:sk=move || src.with(Option::is_none)>{move || shown(src).map(|u| view! { <img src=u alt="" /> })}</span>
    }
}

/// One home's day: the strip of days, what our server made of it, its cameras, hours and videos.
#[component]
pub(super) fn DayPage(home: HomeCtx) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let recaps = expect_context::<Recaps>();
    let tz = move || home.info.with_untracked(|s| s.tz.clone());
    let day = Memo::new(move |was: Option<&String>| recaps.open.with(|o| o.as_ref().map(|o| o.1.clone())).or_else(|| was.cloned()).unwrap_or_default());
    let ms = Memo::new(move |_| day_ms(&day.get(), &tz()).unwrap_or_else(|| midnight(util::now_ms(), &tz())));
    let d = DayVideos::follow(ctx, home, ms.get_untracked());
    Effect::new(move |_| {
        let ms = ms.get();
        if d.day.get_untracked() != ms {
            d.day.set(ms);
        }
    });
    let only: Signal<Option<String>> = recaps.only.into();
    let title = Signal::derive(move || day_title(ms.get(), &home.tz(), ctx.now.get()));
    Effect::new(move |_| {
        if let Some(d) = util::window().document() {
            d.set_title(&fill(w().page.title_recap, &[("date", &title.get())]));
        }
    });
    focus_soon("#day-title");
    // what the server made of it
    let recap = RwSignal::new(None::<DayRecap>);
    Effect::new(move |_| {
        ctx.connects.track();
        let (day, home_id) = (day.get(), home.info.with_untracked(|s| s.id.clone()));
        let today = d.is_today();
        if !today && util::local_get(&seen_key(&home_id)).is_none_or(|was| was < day) {
            util::local_set(&seen_key(&home_id), &day);
        }
        if recap.with_untracked(|r| r.as_ref().is_none_or(|r| r.day != day)) {
            recap.set(kept(&home_id, &day));
        }
        if today {
            return;
        }
        spawn_local(async move {
            // an older home computer, or none that sums up its days: nothing is said
            let Ok(r) = read(ctx, home_id, day.clone()).await else { return };
            if day == recaps.open.with_untracked(|o| o.as_ref().map(|o| o.1.clone())).unwrap_or_default() && recap.try_with_untracked(|was| *was != r) == Some(true) {
                recap.set(r);
            }
        });
    });
    let several = move || ctx.homes.with(|v| v.len() > 1);
    let home_name = Signal::derive(move || if several() { home.info.with(|s| s.name.clone()) } else { String::new() });
    let back_to = Signal::derive(move || if several() { w().recap.your_cameras.into() } else { home.info.with(|s| s.name.clone()) });
    let go_day = Callback::new(move |to: Ms| {
        // with one home, today is the first page
        if to >= d.today() && !several() {
            recaps.back();
        } else {
            recaps.go(stamp(to, &tz(), false), recaps.only.get_untracked());
            focus_soon(".week [aria-current]");
        }
    });
    let pick = Callback::new(move |c: Option<String>| recaps.go(day.get_untracked(), c));
    let open = Callback::new(move |w: Want| {
        if let Some(f) = recaps.opens.get_value() {
            f.run((home, w));
        }
    });
    let open_vid = Callback::new(move |v: Vid| open.run(Want::video(&v, (!d.is_today()).then(|| day.get_untracked()), only.with_untracked(Option::is_none))));
    let film = Layer::new().on_close(|| focus_soon(".film .pic"));
    // the hours nobody was watching: of the chosen camera, or when every one was off
    let off_hours = Signal::derive(move || {
        let Some(r) = recap.get().filter(|_| !d.is_today()) else { return vec![] };
        let off = |c: &CameraRecap, h: usize| {
            let (h0, h1) = (r.start + h as Ms * HOUR, r.start + (h as Ms + 1) * HOUR);
            c.gaps.iter().map(|g| (g[1].min(h1) - g[0].max(h0)).max(0)).sum::<Ms>() > HOUR / 2
        };
        let chosen = only.get();
        let of: Vec<&CameraRecap> = known_gaps(home, &r).into_iter().filter(|c| chosen.as_ref().is_none_or(|x| *x == c.camera)).collect();
        // of all cameras: only when nothing at all is known of that hour
        let all = chosen.is_some() || of.len() == r.cameras.len();
        (0..24).filter(|&h| all && !of.is_empty() && of.iter().all(|c| off(c, h))).collect::<Vec<usize>>()
    });
    let head = move || {
        let n = d.all.with(|v| v.iter().filter(|v| only.with(|c| c.as_ref().is_none_or(|c| *c == v.p.camera))).count());
        let who = only.get().map_or_else(|| w().recap.all_cameras.to_string(), |c| d.name_of(&c));
        view! { <div class="sec-head"><h2 translate="no">{who}</h2><span class="hint">{(d.state.get() == Load::Ready && n > 0).then(|| videos(n, false))}</span></div> }
    };
    view! {
        <section class="daypage" class:wide=move || recap.with(Option::is_none)>
            <Header back=(back_to, Callback::new(move |()| recaps.back())) title=title id="day-title" under=home_name>""</Header>
            <DayStrip d=d go=go_day />
            <div class="two">
                <div class="now">
                    {move || recap.get().filter(|r| !d.is_today() && r.day == day.get()).map(|r| view! { <Summary home=home r=r only=only film=film open=open /> })}
                </div>
                <div class="then">
                    <div class="daybox">
                        <Chips d=d camera=only pick=pick />
                        {head}
                        <Hours d=d camera=only off_hours=off_hours />
                    </div>
                    <Videos d=d camera=only playing=Signal::stored(None) open=open_vid all=Callback::new(move |()| pick.run(None)) />
                </div>
            </div>
        </section>
    }
}

/// The recap's cameras whose gaps say something: one that keeps no pictures between videos has one in
/// every quiet half hour.
fn known_gaps(home: HomeCtx, r: &DayRecap) -> Vec<&CameraRecap> {
    r.cameras.iter().filter(|c| home.info.with(|s| s.cameras.iter().find(|x| x.id == c.camera).is_none_or(|x| x.settings.between != domain::Between::Nothing))).collect()
}

/// What our server made of a finished day: the film, a few moments, and who was off.
#[component]
fn Summary(home: HomeCtx, r: DayRecap, only: Signal<Option<String>>, film: Layer, open: Callback<Want>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let recaps = expect_context::<Recaps>();
    let tz = home.info.with_untracked(|s| s.tz.clone());
    let name = home.info.with_untracked(|s| s.name.clone());
    if recaps.play.get_value() && r.video.is_some() {
        film.open();
    }
    let all = move || only.with(Option::is_none);
    let r = StoredValue::new(r);
    let video = r.with_value(|r| r.video.clone()).filter(|_| !ctx.quota_hit.get_untracked());
    let poster = r.with_value(|r| r.video.as_ref().and_then(|v| v.picture.clone()));
    let card = {
        let (video, tz, name) = (video, tz.clone(), name);
        move || {
            let v = video.clone()?;
            let (tz, name) = (tz.clone(), name.clone());
            Some(if film.is_open() {
                view! { <DayFilm v=v home=name r=r.get_value() tz=tz close=Callback::new(move |()| film.close()) /> }.into_any()
            } else {
                view! {
                    <button type="button" class="bare film" on:click=move |_| { recaps.play.set_value(true); film.open(); }>
                        <span class="pic">{poster.clone().map(|h| view! { <Collage hash=h /> })}<span class="go">{icon::play()}</span></span>
                        <span class="t">{film_seconds(v.secs, w().recap.day_seconds_one, w().recap.day_seconds_other)}</span>
                    </button>
                }
                .into_any()
            })
        }
    };
    let moments = {
        let tz = tz.clone();
        move || {
            r.with_value(|r| {
                let pics = r.moments.iter().map(|m| {
                    let who = r.cameras.iter().find(|c| c.camera == m.camera).map_or_default(|c| c.name.clone());
                    view! { <MomentPic m=m.clone() name=who tz=tz.clone() open=open day=r.day.clone() /> }
                });
                (!r.moments.is_empty()).then(|| view! { <div class="moments" role="group" aria-label=w().recap.from_the_day>{pics.collect_view()}</div> })
            })
        }
    };
    // who was off: for all in one line, the times behind it; for one camera its times
    let times = RwSignal::new(false);
    let off = move || {
        r.with_value(|r| {
            let of: Vec<CameraRecap> = known_gaps(home, r).into_iter().filter(|c| !c.gaps.is_empty() && only.with(|o| o.as_ref().is_none_or(|o| *o == c.camera))).cloned().collect();
            let lines: Vec<String> = of.iter().map(|c| off_line(c, r, &tz)).collect();
            match of.as_slice() {
                [] => None,
                [one] if one.gaps.len() < 3 => Some(view! { <p class="listnote">{lines[0].clone()}</p> }.into_any()),
                _ => {
                    let total = |c: &CameraRecap| fill(w().recap.camera_off_time, &[("name", &c.name), ("duration", &(length((off_ms(c) / 60_000).max(1) * 60, false)))]);
                    let words = fill(w().recap.off_for_a_while, &[("value", &and(&of.iter().map(total).collect::<Vec<_>>()))]);
                    Some(view! {
                        <p class="listnote">{words}" "<button type="button" class="quiet" aria-expanded=move || times.get().to_string() on:click=move |_| times.update(|t| *t = !*t)>{move || if times.get() { w().recap.when } else { w().recap.when_2 }}</button></p>
                        <Show when=move || times.get()>{lines.iter().map(|l| view! { <p class="listnote">{l.clone()}</p> }).collect_view()}</Show>
                    }.into_any())
                }
            }
        })
    };
    view! {
        <Show when=all>{card.clone()}{moments.clone()}</Show>
        {off}
    }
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
fn DayFilm(v: DayVideo, home: String, r: DayRecap, tz: String, close: Callback<()>) -> impl IntoView {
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
    let title = StoredValue::new(fill(w().recap.share_title, &[("home", &home), ("label", &label)]));
    let (name, hash) = (StoredValue::new(recap_file(&home, r.start, &tz, "mp4")), StoredValue::new(v.hash));
    let about = StoredValue::new((r, home, tz));
    let done = move |then: Then| match then {
        Then::Play => playing.set(true),
        Then::Share => line.set(Some((w().recap.ready_tap_share_now.into(), false))),
        Then::Save => {
            if let Some(u) = url.get_untracked() {
                util::save(&u, &name.get_value());
                line.set(Some((w().recap.look_in_your_downloads.into(), false)));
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
        line.set(Some((w().recap.getting_the_film.into(), false)));
        spawn_local(async move {
            let got = async {
                let c = ctx.client_soon().await.ok_or("disconnected")?;
                let bytes = c.fetch(&hash.get_value()).await?;
                let bytes = about.with_value(|(r, home, tz)| saved::day_recap(bytes, r, home, tz));
                let u = blob_url(&bytes, "video/mp4").ok_or_else(|| w().recap.the_file_couldnt_be_made)?;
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
                Err(e) => line.set(Some((fill(w().recap.the_film_didnt_come_try, &[("value", &super::reason(&e))]), true))),
            }
        });
    };
    let share = move |_| {
        let Some(f) = file.get_value() else { return start(Then::Share) };
        spawn_local(async move {
            match util::share(&[f], &title.get_value()).await {
                Err(e) if !e.contains("Abort") => line.try_set(Some((w().recap.it_couldnt_be_shared_save.to_string(), true))),
                _ => line.try_set(None),
            };
        });
    };
    let can_share = util::file(&[], "v.mp4", "video/mp4").is_some_and(|f| util::can_share(&[f]));
    if recaps.play.get_value() {
        recaps.play.set_value(false);
        start(Then::Play);
    }
    let words = film_seconds(v.secs, w().recap.day_seconds_one, w().recap.day_seconds_other);
    let (video, screen, secs) = (NodeRef::<leptos::html::Video>::new(), NodeRef::<leptos::html::Div>::new(), f64::from(v.secs));
    view! {
        <div class="dayfilm">
            <div class="stage" node_ref=screen>
                {move || match url.get().filter(|_| playing.get()) {
                    // no sound in it: muted lets it start by itself
                    Some(u) => view! {
                        <video node_ref=video src=u autoplay=true muted=true playsinline=true aria-label=w().recap.the_days_film></video>
                        <PlayBar video=video whole=screen len=Signal::stored(Some(secs)) quiet=Signal::stored(false) />
                    }.into_any(),
                    None => view! {
                        {poster.get_value().map(|h| view! { <Collage hash=h /> })}
                        <button class="bare bigplay" on:click=move |_| start(Then::Play) disabled=move || busy.get() aria-label=w().recap.play>{icon::play()}</button>
                    }.into_any(),
                }}
            </div>
            <div class="line1"><p class="what"><b>{words}</b></p><button type="button" class="bare square" aria-label=w().recap.close_the_film title=w().shared.close on:click=move |_| close.run(())>{icon::close()}</button></div>
            <div class="line2">
                <button class="secondary" on:click=move |_| start(Then::Save) disabled=move || busy.get()>{icon::save()}{w().shared.save}</button>
                {can_share.then(|| view! { <button class="secondary" on:click=share disabled=move || busy.get()>{icon::share()}{move || if ready.get() { w().recap.share_now } else { w().recap.share }}</button> })}
                <p class="hint" class:bad=move || line.get().is_some_and(|l| l.1) role="status">{move || line.get().map(|l| l.0)}</p>
            </div>
        </div>
    }
}
