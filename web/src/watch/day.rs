//! A home's day (docs/design/02-day.md), the same whichever cameras and whenever: the strip of days,
//! the cameras, the hours, and what moved, in pictures. The home page shows today's; a day's page
//! and a camera's view show any.

#![allow(clippy::large_types_passed_by_value, reason = "DayVideos is a Copy handle of signals, moved into each closure")]

use crate::locales::{fill, w};

use std::collections::HashMap;

use domain::{Ms, Recording, days_from_civil};
use leptos::prelude::*;
use leptos::task::spawn_local;
use protocol::Query;
use wasm_bindgen::{JsCast, JsValue};

use super::parts::{and, since};
use super::time::{DAY, clock, day_label, hm, hms, hour_label, hour_short, length, midnight, short_weekday, stamp};
use super::{Ctx, HomeCtx, calm, focus, focus_soon, icon, visible};
use crate::cache;
use crate::util;

/// Pictures of an hour before "3 more".
const PICKS: usize = 3;
/// Today's newest are always shown, whatever their hour.
const NEWEST: usize = 6;
/// A day with no more than this shows them all, with no hours.
const FEW: usize = 12;
/// An hour opened whole shows this many at a time.
const WHOLE: usize = 60;
/// The strip's days, before an older one is asked for.
const STRIP: i64 = 14;
/// A page scrolled no further than this is at its top, px.
const TOP: f64 = 60.0;

/// The day's list, as read.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) enum Load {
    Loading,
    /// no camera's list came: why
    Failed(String),
    /// not connected, and nothing kept from before
    Lost,
    Ready,
}

/// A video of the day: its record, its hour, its time ("15:02"; "15:02:10" when the camera made two
/// in that minute).
#[derive(Clone, PartialEq, Debug)]
pub(crate) struct Vid {
    pub p: Recording,
    pub hour: usize,
    pub time: String,
}

/// A home's videos of a day, all its cameras', kept current.
#[derive(Clone, Copy)]
pub(super) struct DayVideos {
    ctx: Ctx,
    home: HomeCtx,
    /// its midnight, in the home's time zone
    pub day: RwSignal<Ms>,
    /// newest first
    pub all: RwSignal<Vec<Vid>>,
    pub state: RwSignal<Load>,
    /// the cameras (ids) whose list didn't come
    pub failed: RwSignal<Vec<String>>,
    /// a list read since, with videos that aren't in `all`: they go in when the person says so
    waiting: RwSignal<Option<Vec<Vid>>>,
    /// hours shown whole, and how many of each
    whole: RwSignal<HashMap<usize, usize>>,
    /// a newer read drops an older one
    turn: StoredValue<u32>,
    /// when each camera's whole list was read last
    whole_at: StoredValue<HashMap<String, Ms>>,
    /// the person did something, last
    touched: StoredValue<Ms>,
}

/// The day's end: the next midnight.
fn end_of(day: Ms, tz: &str) -> Ms {
    midnight(day + DAY + DAY / 2, tz)
}

/// What moved, newest first, each with its hour and time.
fn vids(mut v: Vec<Recording>, day: Ms, end: Ms, tz: &str) -> Vec<Vid> {
    // movement only (light changes and false starts keep no video); one over midnight is its first day's
    v.retain(|p| (p.open || p.is_movement()) && p.start >= day && p.start < end);
    v.sort_by(|a, b| b.start.cmp(&a.start).then_with(|| a.camera.cmp(&b.camera)));
    let mut minutes: HashMap<(String, Ms), usize> = HashMap::new();
    for p in &v {
        *minutes.entry((p.camera.clone(), p.start / 60_000)).or_default() += 1;
    }
    v.into_iter()
        .map(|p| {
            let hour = clock(p.start, tz)[3].clamp(0, 23) as usize;
            let time = if minutes[&(p.camera.clone(), p.start / 60_000)] > 1 { hms(p.start, tz) } else { hm(p.start, tz) };
            Vid { p, hour, time }
        })
        .collect()
}

/// An hour of the list, or the whole of a day with few videos (no hour).
#[derive(Clone, PartialEq, Debug)]
struct Group {
    hour: Option<usize>,
    shown: Vec<Vid>,
    more: usize,
}

/// Which of an hour's videos stand for it: those that must, then each camera's best, then the best of
/// the rest; in order of time.
fn picks(hour: &[(usize, &Vid)], must: usize, most: usize) -> Vec<Vid> {
    if hour.len() <= most {
        return hour.iter().map(|(_, v)| (*v).clone()).collect();
    }
    let mut best: Vec<&(usize, &Vid)> = hour.iter().collect();
    best.sort_by(|a, b| (b.1.p.open, b.1.p.worth()).partial_cmp(&(a.1.p.open, a.1.p.worth())).unwrap_or(std::cmp::Ordering::Equal));
    let mut taken: Vec<usize> = hour.iter().filter(|(i, _)| *i < must).map(|(i, _)| *i).collect();
    for once in [true, false] {
        for (i, v) in &best {
            if taken.len() >= most {
                break;
            }
            let again = hour.iter().any(|(j, w)| taken.contains(j) && w.p.camera == v.p.camera);
            if !taken.contains(i) && (!once || !again) {
                taken.push(*i);
            }
        }
    }
    hour.iter().filter(|(i, _)| taken.contains(i)).map(|(_, v)| (*v).clone()).collect()
}

/// The list as it shows: by hour, `picks` of each, the hours in `whole` whole. `newest`: this many of
/// the first are always there.
fn groups(v: &[Vid], whole: &HashMap<usize, usize>, newest: usize) -> Vec<Group> {
    if v.len() <= FEW {
        return if v.is_empty() { vec![] } else { vec![Group { hour: None, shown: v.to_vec(), more: 0 }] };
    }
    let mut out: Vec<Group> = vec![];
    let all: Vec<(usize, &Vid)> = v.iter().enumerate().collect();
    for hour in all.chunk_by(|a, b| a.1.hour == b.1.hour) {
        let h = hour[0].1.hour;
        let shown = match whole.get(&h) {
            Some(&n) => hour.iter().take(n).map(|(_, v)| (*v).clone()).collect(),
            None => picks(hour, newest, PICKS),
        };
        out.push(Group { hour: Some(h), more: hour.len() - shown.len(), shown });
    }
    out
}

/// The part of a recording's picture that shows in a 16:10 frame, around what moved: x, y, width and
/// height, as fractions of the picture.
fn crop(p: &Recording) -> [f64; 4] {
    const FRAME: f64 = 1.6;
    let a = if p.width > 0 && p.height > 0 { f64::from(p.width) / f64::from(p.height) } else { 16.0 / 9.0 };
    let widest = (FRAME / a).min(1.0);
    let edge = |i: usize, f: fn(f64, f64) -> f64, from: f64| p.boxes.iter().map(|b| f64::from(b[i])).fold(from, f);
    let (x0, y0, x1, y1) = if p.boxes.is_empty() { (0.0, 0.0, 1.0, 1.0) } else { (edge(0, f64::min, 1.0), edge(1, f64::min, 1.0), edge(2, f64::max, 0.0), edge(3, f64::max, 0.0)) };
    // half as much again as what moved, and never a small detail
    let w = ((x1 - x0) * 1.5).max((y1 - y0) * 1.5 * FRAME / a).clamp(widest * 0.6, widest);
    let h = (w * a / FRAME).min(1.0);
    [(f64::midpoint(x0, x1) - w / 2.0).clamp(0.0, 1.0 - w), (f64::midpoint(y0, y1) - h / 2.0).clamp(0.0, 1.0 - h), w, h]
}

/// The style of a picture of which `[x, y, w, h]` fills its frame.
pub(super) fn crop_style([x, y, w, h]: [f64; 4]) -> String {
    let (w, h) = (w.max(0.01), h.max(0.01));
    format!("width:{:.3}%;height:{:.3}%;left:{:.3}%;top:{:.3}%", 100.0 / w, 100.0 / h, -100.0 * x / w, -100.0 * y / h)
}

/// What was recognised in a recording: "Pet", "Person, pet"; empty: nothing, or nobody looked.
pub(super) fn seen_words(p: &Recording, in_sentence: bool) -> String {
    use domain::Subject;
    p.recognition
        .iter()
        .flat_map(|r| &r.sightings)
        .enumerate()
        .map(|(i, seen)| match (seen.subject, in_sentence || i > 0) {
            (Subject::Person, false) => w().day.seen_person,
            (Subject::Person, true) => w().day.seen_person_inline,
            (Subject::Pet, false) => w().day.seen_pet,
            (Subject::Pet, true) => w().day.seen_pet_inline,
            (Subject::Bird, false) => w().day.seen_bird,
            (Subject::Bird, true) => w().day.seen_bird_inline,
            (Subject::Vehicle, false) => w().day.seen_vehicle,
            (Subject::Vehicle, true) => w().day.seen_vehicle_inline,
            (Subject::Other, false) => w().day.seen_other,
            (Subject::Other, true) => w().day.seen_other_inline,
        })
        .collect::<Vec<_>>()
        .join(w().shared.list_separator)
}

/// How long a video is, s: what moved, and what the camera kept before and after it.
fn video_secs(d: DayVideos, p: &Recording) -> i64 {
    let before = d.home.info.with_untracked(|s| s.cameras.iter().find(|c| c.id == p.camera).map_or(0, |c| i64::from(c.settings.pre_roll_s)));
    p.video_end.map_or_else(|| (p.end - p.start) / 1000, |end| (end - p.start) / 1000 + before).max(1)
}

/// "0:14", "12:40"
pub(super) fn minutes(secs: i64) -> String {
    format!("{}:{:02}", secs / 60, secs % 60)
}

pub(super) fn videos(n: usize, in_sentence: bool) -> String {
    if n == 0 {
        return if in_sentence { w().day.videos_zero_inline } else { w().day.videos_zero }.into();
    }
    let template = if crate::locales::lang().one(n as i64) { w().day.videos_one } else { w().day.videos_other };
    fill(template, &[("n", &n)])
}

/// A day from an address (`2026-12-12`), as days since 1970.
pub(super) fn parse_day(s: &str) -> Option<i64> {
    let mut it = s.split('-').map(|x| x.parse::<i64>().ok());
    let (y, m, d) = (it.next()??, it.next()??, it.next()??);
    ((1..=12).contains(&m) && (1..=31).contains(&d)).then(|| days_from_civil(y, m, d))
}

/// That day's midnight in the home's time zone.
pub(super) fn day_ms(day: &str, tz: &str) -> Option<Ms> {
    parse_day(day).map(|d| midnight(d * DAY + DAY / 2, tz))
}

impl DayVideos {
    /// Follows `day` of the home while the page shows it: read on each connect, today again every
    /// 20 s while it's seen.
    pub(super) fn follow(ctx: Ctx, home: HomeCtx, day: Ms) -> Self {
        let d = Self {
            ctx,
            home,
            day: RwSignal::new(day),
            all: RwSignal::new(vec![]),
            state: RwSignal::new(Load::Loading),
            failed: RwSignal::new(vec![]),
            waiting: RwSignal::new(None),
            whole: RwSignal::new(HashMap::new()),
            turn: StoredValue::new(0),
            whole_at: StoredValue::new(HashMap::new()),
            touched: StoredValue::new(0),
        };
        // the cameras it's read of: one that joined is read too
        let cameras = Memo::new(move |_| d.cameras());
        Effect::new(move |prev: Option<Ms>| {
            let day = d.day.get();
            ctx.connects.track();
            let some = cameras.with(|c| !c.is_empty());
            if prev != Some(day) {
                d.start_over();
            }
            if some {
                d.read(true);
            } else if ctx.fresh.get() {
                d.state.set(Load::Ready);
            }
            day
        });
        let timer = util::Interval::new(20_000, move || {
            // and 5 min into the next day: what ended at midnight
            let now = util::now_ms();
            if ctx.connected.get_untracked() && visible() && d.day.get_untracked() + DAY + 300_000 > now {
                d.read(false);
            }
        });
        let timer = StoredValue::new_local(Some(timer));
        let seen = window_event_listener_untyped("visibilitychange", move |_| {
            if visible() && ctx.connected.get_untracked() && d.day.get_untracked() + DAY > util::now_ms() {
                d.read(false);
            }
        });
        let hand = window_event_listener(leptos::ev::pointerdown, move |_| d.touched.set_value(util::now_ms()));
        on_cleanup(move || {
            timer.set_value(None);
            seen.remove();
            hand.remove();
        });
        d
    }

    pub(super) fn tz(self) -> String {
        self.home.info.with_untracked(|s| s.tz.clone())
    }

    /// The home's cameras, by name.
    fn cameras(self) -> Vec<(String, String)> {
        let mut v: Vec<(String, String)> = self.home.info.with(|s| s.cameras.iter().filter(|c| !c.pending).map(|c| (c.id.clone(), c.name.clone())).collect());
        v.sort_by_key(|(_, name)| name.to_lowercase());
        v
    }

    pub(super) fn name_of(self, camera: &str) -> String {
        self.home.info.with(|s| s.cameras.iter().find(|c| c.id == camera).map(|c| c.name.clone())).unwrap_or_default()
    }

    pub(super) fn name_now(self, camera: &str) -> String {
        untrack(|| self.name_of(camera))
    }

    /// The day's lists were read on this connection, not only kept from before.
    pub(super) fn read_now(self) -> bool {
        self.whole_at.with_value(|w| !w.is_empty())
    }

    /// The lists as read now don't have this video any more.
    pub(super) fn fresh_without(self, p: &Recording) -> bool {
        self.read_now()
            && !self.all.with_untracked(|v| v.iter().any(|v| v.p.id == p.id && v.p.camera == p.camera))
            && !self.waiting.with_untracked(|w| w.as_ref().is_some_and(|w| w.iter().any(|v| v.p.id == p.id && v.p.camera == p.camera)))
    }

    /// The home's midnight now.
    pub(super) fn today(self) -> Ms {
        midnight(self.ctx.now.get().max(util::now_ms()), &self.tz())
    }

    pub(super) fn is_today(self) -> bool {
        self.day.get() >= self.today()
    }

    /// Another day: what was seen of it last time, at once.
    fn start_over(self) {
        self.whole.set(HashMap::new());
        self.whole_at.set_value(HashMap::new());
        self.waiting.set(None);
        self.failed.set(vec![]);
        let (home_id, day, tz) = (self.home_id(), self.day.get_untracked(), self.tz());
        let kept: Option<Vec<Recording>> = cache::get(&cache::videos(&home_id, day)).map(|k| k.1);
        self.state.set(if kept.is_some() { Load::Ready } else { Load::Loading });
        self.all.set(vids(kept.unwrap_or_default(), day, end_of(day, &tz), &tz));
    }

    fn home_id(self) -> String {
        self.home.info.with_untracked(|s| s.id.clone())
    }

    /// Ask every camera's list: the whole day, or (`!whole`, today) only what's new since.
    pub(super) fn read(self, whole: bool) {
        let Some(c) = self.ctx.client.get_untracked() else {
            if self.state.get_untracked() == Load::Loading && !self.ctx.starting.get_untracked() {
                self.state.set(Load::Lost);
            }
            return;
        };
        self.turn.update_value(|t| *t += 1);
        let (mine, day, tz, home_id) = (self.turn.get_value(), self.day.get_untracked(), self.tz(), self.home_id());
        let (end, now) = (end_of(day, &tz), util::now_ms());
        let cameras = untrack(|| self.cameras());
        // from a little before each one's newest: it may have ended since, or come late
        let from = |camera: &str| {
            let old = self.whole_at.with_value(|w| w.get(camera).is_none_or(|at| now - at > 300_000));
            let newest = self.newest_known(camera);
            if whole || old { (day, true) } else { (newest.map_or(day, |t| (t - 600_000).max(day)), false) }
        };
        let asks: Vec<(String, Ms, bool)> = cameras.into_iter().map(|(id, _)| (id.clone(), from(&id).0, from(&id).1)).collect();
        spawn_local(async move {
            let got =
                futures::future::join_all(asks.iter().map(|(camera, from, _)| c.query::<Vec<Recording>>(Query::Recordings { home_id: home_id.clone(), camera: camera.clone(), from: *from, to: end })))
                    .await;
            if self.turn.try_get_value() != Some(mine) {
                return;
            }
            let mut recordings: Vec<Recording> = self.known();
            let (mut failed, mut why) = (vec![], String::new());
            for ((camera, from, all), r) in asks.into_iter().zip(got) {
                match r {
                    Ok(new) => {
                        recordings.retain(|p| p.camera != camera || p.start < from);
                        recordings.extend(new.into_iter().filter(|p| p.start >= from));
                        if all {
                            self.whole_at.update_value(|w| {
                                w.insert(camera, now);
                            });
                        }
                    }
                    Err(e) => {
                        failed.push(camera);
                        why = e;
                    }
                }
            }
            if why == "disconnected" {
                if self.state.get_untracked() == Load::Loading {
                    self.state.set(Load::Lost);
                }
                return;
            }
            let none = !failed.is_empty() && recordings.is_empty();
            self.failed.set(failed);
            if none && self.state.get_untracked() != Load::Ready {
                self.state.set(Load::Failed(super::reason_sentence(&why)));
                return;
            }
            cache::put(&cache::videos(&home_id, day), &recordings);
            self.arrived(vids(recordings, day, end, &tz));
        });
    }

    /// Everything known of the day, shown or waiting.
    fn known(self) -> Vec<Recording> {
        let of = |v: &Vec<Vid>| v.iter().map(|v| v.p.clone()).collect();
        self.waiting.with_untracked(|w| w.as_ref().map(of)).unwrap_or_else(|| self.all.with_untracked(of))
    }

    fn newest_known(self, camera: &str) -> Option<Ms> {
        let of = |v: &Vec<Vid>| v.iter().find(|v| v.p.camera == camera).map(|v| v.p.start);
        self.waiting.with_untracked(|w| w.as_ref().map(of)).unwrap_or_else(|| self.all.with_untracked(of))
    }

    /// A list came. New videos would move every picture: they go in at once only where nobody is
    /// looking further down, or about to tap.
    fn arrived(self, v: Vec<Vid>) {
        let first = self.state.get_untracked() != Load::Ready || self.all.with_untracked(Vec::is_empty);
        let news = self.all.with_untracked(|had| v.iter().any(|n| !had.iter().any(|h| h.p.id == n.p.id && h.p.camera == n.p.camera)));
        let idle = util::window().scroll_y().unwrap_or(0.0) < TOP && util::now_ms() - self.touched.get_value() > 10_000;
        if first || !news || idle {
            self.waiting.set(None);
            if self.all.with_untracked(|had| *had != v) {
                self.all.set(v);
            }
        } else {
            // what changed in those shown shows; what went, goes
            let shown: Vec<Vid> = self.all.with_untracked(|had| v.iter().filter(|n| had.iter().any(|h| h.p.id == n.p.id && h.p.camera == n.p.camera)).cloned().collect());
            if self.all.with_untracked(|had| *had != shown) {
                self.all.set(shown);
            }
            self.waiting.set(Some(v));
        }
        self.state.set(Load::Ready);
    }

    /// Videos that came since, from `camera` or any, and wait to be shown.
    pub(super) fn news(self, camera: Option<&str>) -> usize {
        let of = |v: &Vec<Vid>| v.iter().filter(|v| camera.is_none_or(|c| c == v.p.camera)).count();
        self.waiting.with(|w| w.as_ref().map_or(0, of)).saturating_sub(self.all.with(of))
    }

    pub(super) fn show_news(self) {
        if let Some(v) = self.waiting.get_untracked() {
            self.waiting.set(None);
            self.all.set(v);
        }
    }

    /// A video was deleted here.
    pub(super) fn gone(self, camera: &str, id: &str) {
        let not = |v: &mut Vec<Vid>| v.retain(|v| v.p.id != id || v.p.camera != camera);
        self.all.update(not);
        self.waiting.update(|w| {
            if let Some(w) = w {
                not(w);
            }
        });
        cache::put(&cache::videos(&self.home_id(), self.day.get_untracked()), &self.known());
    }

    /// The day's videos from `camera`, or all.
    pub(super) fn of(self, camera: Option<&str>) -> Vec<Vid> {
        self.all.with(|v| v.iter().filter(|v| camera.is_none_or(|c| c == v.p.camera)).cloned().collect())
    }

    /// The video beside `p`: the later one or the earlier one, from `camera` or any.
    pub(super) fn beside(self, p: &Recording, camera: Option<&str>, later: bool) -> Option<Vid> {
        self.all.with(|v| {
            let of = |v: &&Vid| camera.is_none_or(|c| c == v.p.camera);
            let here = |v: &Vid| v.p.id == p.id && v.p.camera == p.camera;
            let i = v.iter().position(here);
            // one that isn't of this list (another day's): the nearest in time
            let i = i.unwrap_or_else(|| v.iter().position(|v| v.p.start < p.start).unwrap_or(v.len()));
            if later { v[..i].iter().rev().find(of).cloned() } else { v.get(i..).unwrap_or_default().iter().filter(|v| !here(v)).find(of).cloned() }
        })
    }

    /// Hour `h` whole from now on, or the nearest one with videos from `camera` (ties: the later one);
    /// which. The list goes there.
    pub(super) fn jump(self, h: usize, camera: Option<&str>) -> Option<usize> {
        let to = self.all.with_untracked(|v| v.iter().filter(|v| camera.is_none_or(|c| c == v.p.camera)).map(|v| v.hour).min_by_key(|&x| (x.abs_diff(h), std::cmp::Reverse(x))))?;
        self.open_hour(to);
        request_animation_frame(move || {
            let doc = util::window().document();
            let found = doc.as_ref().and_then(|d| d.get_element_by_id(&format!("hour-{to}")).or_else(|| d.query_selector(&format!(".vid[data-hour=\"{to}\"]")).ok().flatten()));
            if let Some(el) = found {
                let o = web_sys::ScrollIntoViewOptions::new();
                o.set_block(web_sys::ScrollLogicalPosition::Start);
                o.set_behavior(if calm() { web_sys::ScrollBehavior::Auto } else { web_sys::ScrollBehavior::Smooth });
                el.scroll_into_view_with_scroll_into_view_options(&o);
            }
        });
        Some(to)
    }

    fn open_hour(self, h: usize) {
        self.whole.update(|w| {
            *w.entry(h).or_default() += WHOLE;
        });
    }

    /// The hour a video is in shows it: whole, if it's behind "3 more".
    pub(super) fn reveal(self, v: &Vid) {
        let (hour, sel) = (v.hour, vid_sel(&v.p));
        request_animation_frame(move || {
            if util::window().document().and_then(|d| d.query_selector(&sel).ok().flatten()).is_none() {
                self.open_hour(hour);
            }
        });
    }
}

/// What finds a video's picture on the page.
pub(super) fn vid_sel(p: &Recording) -> String {
    format!(".vid[data-camera=\"{}\"][data-id=\"{}\"]", p.camera, p.id)
}

/// The last days, today at the end, and any other through the calendar. `go`: the chosen day's
/// midnight.
#[component]
pub(super) fn DayStrip(d: DayVideos, go: Callback<Ms>) -> impl IntoView {
    let tz = d.tz();
    let today = Memo::new(move |_| d.today());
    let days = {
        let tz = tz.clone();
        Memo::new(move |_| {
            let (today, on) = (today.get(), d.day.get());
            let back = |from: Ms, n: i64| midnight(from + DAY / 2 - n * DAY, &tz);
            let first = back(today, STRIP - 1);
            let mut v: Vec<Ms> = if on < first { (-3..=3).rev().map(|n| back(on, n)).collect() } else { (1..STRIP).rev().map(|n| back(today, n)).collect() };
            v.push(today);
            v
        })
    };
    let row = NodeRef::<leptos::html::Div>::new();
    // the chosen day in view, today when it's today
    Effect::new(move |_| {
        d.day.track();
        days.track();
        request_animation_frame(move || {
            let Some(row) = row.try_get_untracked().flatten() else { return };
            if let Ok(Some(on)) = row.query_selector("[aria-current]")
                && let Ok(on) = on.dyn_into::<web_sys::HtmlElement>()
            {
                row.set_scroll_left(f64::from(on.offset_left() - (row.client_width() - on.offset_width()) * 3 / 4) as _);
            }
        });
    });
    let input = NodeRef::<leptos::html::Input>::new();
    let pick = move |_| {
        if let Some(i) = input.get_untracked()
            && !util::call(&i, "showPicker", &JsValue::UNDEFINED)
        {
            let _ = i.focus();
            i.click();
        }
    };
    let chosen = {
        let tz = tz.clone();
        move |e: leptos::ev::Event| {
            if let Some(day) = day_ms(&event_target_value(&e), &tz) {
                go.run(day.min(today.get_untracked()));
            }
        }
    };
    let ymd = {
        let tz = tz.clone();
        move |ms: Ms| stamp(ms, &tz, false)
    };
    let (max, value) = (ymd.clone(), ymd);
    // one stop for the Tab key; the arrows go to the others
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
    view! {
        <nav class="week" aria-label=w().day.days>
            <button class="bare day cal" aria-label=w().day.pick_a_date title=w().day.pick_a_date on:click=pick>{icon::calendar()}</button>
            <input type="date" class="datepick" tabindex="-1" aria-hidden="true" node_ref=input max=move || max(today.get()) prop:value=move || value(d.day.get()) on:change=chosen />
            <div class="days" node_ref=row on:keydown=keys>
                <For each=move || days.get() key=|d| *d let:day>
                    {
                        let on = move || d.day.get() == day;
                        let [_, _, date, ..] = clock(day, &tz);
                        let name = { let tz = tz.clone(); move || if day == today.get() { w().dates.date_today.to_string() } else { short_weekday(day, &tz).to_string() } };
                        let label = { let tz = tz.clone(); move || day_label(day, &tz, d.ctx.now.get(), false) };
                        view! {
                            <button class="bare day" aria-current=move || on().then_some("date") aria-label=label tabindex=move || if on() { 0 } else { -1 } on:click=move |_| go.run(day)>
                                <span>{name}</span><b>{date}</b>
                            </button>
                        }
                    }
                </For>
            </div>
        </nav>
    }
}

/// The cameras to choose from, with how many videos each has that day; nothing with one camera.
#[component]
pub(super) fn Chips(d: DayVideos, camera: Signal<Option<String>>, pick: Callback<Option<String>>) -> impl IntoView {
    let cameras = Memo::new(move |_| d.cameras());
    let count = move |c: Option<&str>| (d.state.get() == Load::Ready).then(|| d.all.with(|v| v.iter().filter(|v| c.is_none_or(|c| c == v.p.camera)).count()));
    let chip = move |id: Option<String>, name: String| {
        let on = {
            let id = id.clone();
            Memo::new(move |_| camera.get() == id)
        };
        let n = {
            let id = id.clone();
            Memo::new(move |_| count(id.as_deref()))
        };
        let el = NodeRef::<leptos::html::Button>::new();
        Effect::new(move |_| {
            if !on.get() {
                return;
            }
            request_animation_frame(move || {
                if let Some(b) = el.try_get_untracked().flatten()
                    && let Some(row) = b.parent_element()
                {
                    row.set_scroll_left(f64::from(b.offset_left() - (row.client_width() - b.offset_width()) / 2) as _);
                }
            });
        });
        view! {
            <button class="chip" node_ref=el aria-pressed=move || on.get().to_string() translate="no" on:click=move |_| pick.run(id.clone())>
                {name}{move || n.get().filter(|n| *n > 0).map(|n| view! { " "<small>{n}</small> })}
            </button>
        }
    };
    move || {
        let v = cameras.get();
        (v.len() > 1).then(|| {
            view! {
                <div class="chips" role="group" aria-label=w().shared.cameras>
                    {chip(None, w().day.all.into())}
                    {v.into_iter().map(|(id, name)| chip(Some(id), name)).collect_view()}
                </div>
            }
        })
    }
}

/// The day at a glance: how many videos each hour has, and a way to go to one. For the keyboard and
/// screen readers it is one slider.
#[component]
#[allow(clippy::too_many_lines, reason = "the bar, its keys and its words belong together")]
pub(super) fn Hours(
    d: DayVideos,
    camera: Signal<Option<String>>,
    /// of a finished day: the hours nobody was watching
    #[prop(default = Signal::stored(vec![]))]
    off_hours: Signal<Vec<usize>>,
) -> impl IntoView {
    let counts = Memo::new(move |_| {
        let mut c = [0usize; 24];
        d.all.with(|v| v.iter().filter(|v| camera.with(|c| c.as_ref().is_none_or(|c| *c == v.p.camera))).for_each(|v| c[v.hour] += 1));
        c
    });
    // today: the minute now; a past day: none
    let now = Memo::new(move |_| {
        let (day, now) = (d.day.get(), d.ctx.now.get().max(util::now_ms()));
        d.is_today().then(|| ((now - day) / 60_000).clamp(0, 1439) as usize)
    });
    // the chosen camera is offline: nothing is known of it since this hour
    let off = Memo::new(move |_| {
        let id = camera.get()?;
        let seen = d.home.info.with(|s| s.cameras.iter().find(|c| c.id == id).filter(|c| !c.online).map(|c| c.seen))?;
        let (day, tz) = (d.day.get(), d.tz());
        (d.is_today() && d.ctx.connected.get() && seen > 0).then(|| if seen < day { 0 } else { clock(seen, &tz)[3] as usize + 1 })
    });
    // the hour under the finger, or chosen with the arrows
    let held = RwSignal::new(None::<usize>);
    let at = RwSignal::new(None::<usize>);
    Effect::new(move |_| {
        d.day.track();
        camera.track();
        at.set(None);
    });
    let last = Memo::new(move |_| counts.with(|c| (0..24).rev().find(|h| c[*h] > 0)));
    let value = move || held.get().or_else(|| at.get()).or_else(|| last.get()).unwrap_or(0);
    let words = move |h: usize| {
        let n = counts.with(|c| c[h]);
        let what = if n == 0 && (off.get().is_some_and(|o| h >= o) || off_hours.with(|o| o.contains(&h))) { w().day.camera_off.into() } else { videos(n, true) };
        fill(w().day.hour_status, &[("time", &hour_label(h)), ("status", &what)])
    };
    let go = move |h: usize| {
        let to = d.jump(h, camera.get_untracked().as_deref());
        at.set(to);
        if let Some(to) = to {
            let n = counts.with_untracked(|c| c[to]);
            let template = if to == h { w().day.hour_selected } else { w().day.hour_nearest };
            d.ctx.frame.say(fill(template, &[("time", &hour_label(to)), ("videos", &videos(n, true))]), false);
        }
    };
    let hour_at = |e: &leptos::ev::PointerEvent| -> usize {
        let Some(el) = e.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) else { return 0 };
        let r = el.get_bounding_client_rect();
        ((e.client_x() - r.left()) / r.width().max(1.0) * 24.0).floor().clamp(0.0, 23.0) as usize
    };
    let down = move |e: leptos::ev::PointerEvent| {
        if e.button() == 0 {
            if let Some(el) = e.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) {
                let _ = el.set_pointer_capture(e.pointer_id());
            }
            held.set(Some(hour_at(&e)));
        }
    };
    let moved = move |e: leptos::ev::PointerEvent| {
        if held.with_untracked(Option::is_some) {
            held.set(Some(hour_at(&e)));
        }
    };
    let up = move |_| {
        if let Some(h) = held.get_untracked() {
            held.set(None);
            go(h);
        }
    };
    let keys = move |e: leptos::ev::KeyboardEvent| {
        let c = counts.get_untracked();
        let v = value();
        let to = match e.key().as_str() {
            "ArrowLeft" | "ArrowDown" => (0..v).rev().find(|h| c[*h] > 0),
            "ArrowRight" | "ArrowUp" => (v + 1..24).find(|h| c[*h] > 0),
            "Home" => (0..24).find(|h| c[*h] > 0),
            "End" => (0..24).rev().find(|h| c[*h] > 0),
            "Enter" | " " => {
                e.prevent_default();
                go(v);
                focus_soon(format!("#hour-{v} .vid"));
                return;
            }
            _ => return,
        };
        e.prevent_default();
        if to.is_some() {
            at.set(to);
        }
    };
    let cols = move || {
        let (c, now, off) = (counts.get(), now.get(), off.get());
        let max = c.iter().copied().max().unwrap_or(1).max(1);
        (0..24)
            .map(|h| {
                let class = if c[h] > 0 {
                    "hb has"
                } else if now.is_some_and(|m| h > m / 60) {
                    "hb later"
                } else if off.is_some_and(|o| h >= o) || off_hours.with(|o| o.contains(&h)) {
                    "hb off"
                } else {
                    "hb none"
                };
                view! { <i class=class class:in=move || held.get().or_else(|| at.get()) == Some(h)><b style=format!("--h:{:.2}", c[h] as f64 / max as f64)></b></i> }
            })
            .collect_view()
    };
    let far = move || midnight(d.day.get() + DAY / 2, &d.tz()) != midnight(d.day.get() + DAY / 2, "");
    // a day with a handful needs no chart
    let some = Memo::new(move |_| counts.with(|c| c.iter().sum::<usize>()) >= NEWEST);
    view! {
        <Show when=move || some.get()>
            <div class="hours">
                <div class="cols" role="slider" tabindex="0" aria-label=w().day.hour aria-valuemin="0" aria-valuemax="23" aria-valuenow=value aria-valuetext=move || words(value())
                    on:pointerdown=down on:pointermove=moved on:pointerup=up on:pointercancel=move |_| held.set(None) on:keydown=keys>
                    {cols}
                    {move || now.get().map(|m| view! { <i class="nowline" style:left=format!("{:.2}%", m as f64 / 14.4)></i> })}
                    {move || held.get().map(|h| { let class = if h > 11 { "tip right" } else { "tip" }; view! { <span class=class style:left=format!("{:.2}%", (h as f64 + 0.5) / 0.24)>{words(h)}</span> } })}
                </div>
                <div class="lab" aria-hidden="true">{[0, 6, 12, 18].map(|h| view! { <span>{move || hour_short(h)}</span> })}</div>
                {move || far().then(|| view! { <p class="hint">{w().day.times_are_the_homes}</p> })}
            </div>
        </Show>
    }
}

/// A picture of a video: fetched once it comes near the screen, around what moved.
#[component]
fn VidPic(ctx: Ctx, p: Recording) -> impl IntoView {
    let pic = RwSignal::new(None::<String>);
    let el = NodeRef::<leptos::html::Span>::new();
    let viewer = StoredValue::new_local(None::<util::Observer>);
    let near = RwSignal::new(false);
    Effect::new(move |_| {
        let Some(e) = el.get() else { return };
        let o = js_sys::Object::new();
        util::set(&o, "rootMargin", "50% 0px");
        viewer.set_value(util::Observer::new("IntersectionObserver", &o, &[&e], move |entries| {
            if entries.iter().any(|x| util::get(&x, "isIntersecting").is_truthy()) && near.try_get_untracked() == Some(false) {
                near.set(true);
            }
        }));
    });
    let style = crop_style(crop(&p));
    // one that still records has none of its own yet: the camera's newest
    let newest = {
        let (camera, none) = (p.camera.clone(), p.open && p.picture.is_none());
        Memo::new(move |_| if none { ctx.pics.latest.with(|m| m.get(&camera).map(|x| x.0.clone())) } else { None })
    };
    let hash = p.picture;
    // once near, and once there's a connection to ask
    Effect::new(move |_| {
        ctx.connects.track();
        if !near.get() || pic.with_untracked(Option::is_some) {
            return;
        }
        let Some(h) = hash.clone() else { return pic.set(Some(String::new())) };
        let Some(c) = ctx.client.get_untracked() else { return };
        spawn_local(async move {
            let u = ctx.pics.url(&c, &h).await;
            pic.try_set(Some(u.unwrap_or_default()));
        });
    });
    view! {
        <span class="shot" class:sk=move || pic.with(Option::is_none) node_ref=el>
            {move || newest.get().or_else(|| pic.get()).map(|u| if u.is_empty() {
                view! { <span class="none">{w().day.no_picture}</span> }.into_any()
            } else {
                view! { <img src=u alt="" style=style.clone() on:error=move |_| pic.set(Some(String::new())) /> }.into_any()
            })}
        </span>
    }
}

/// How a video that has no end yet is: it still records, or it was cut short (the camera went away
/// before closing it: it makes one at a time).
pub(super) fn recording(d: DayVideos, p: &Recording) -> bool {
    p.open && d.home.info.with(|s| s.cameras.iter().any(|c| c.id == p.camera && c.online)) && d.all.with(|v| v.iter().find(|v| v.p.camera == p.camera).is_none_or(|v| v.p.id == p.id))
}

/// One video of the list: its picture, its length, when, where and what.
#[component]
pub(super) fn VidCard(d: DayVideos, v: Vid, place: Signal<bool>, playing: Signal<Option<(String, String)>>, open: Callback<Vid>) -> impl IntoView {
    let p = v.p.clone();
    let secs = video_secs(d, &p);
    let name = {
        let c = p.camera.clone();
        Memo::new(move |_| d.name_of(&c))
    };
    let on = {
        let key = (p.camera.clone(), p.id.clone());
        Memo::new(move |_| playing.with(|x| x.as_ref() == Some(&key)))
    };
    let live = {
        let p = p.clone();
        Memo::new(move |_| p.open && recording(d, &p))
    };
    let (seen, is_open, time, hour) = (seen_words(&p, false), p.open, v.time.clone(), v.hour);
    let label = {
        let (seen, time) = (seen_words(&p, true), time.clone());
        move || {
            let what = if !is_open {
                length(secs, true)
            } else if live.get() {
                w().day.recording_now.into()
            } else {
                w().day.the_end_is_missing.into()
            };
            let template = if seen.is_empty() { w().day.video_label } else { w().day.video_seen };
            let video = fill(template, &[("time", &time), ("name", &name.get()), ("seen", &seen), ("status", &what)]);
            if on.get() { fill(w().day.video_playing, &[("video", &video)]) } else { video }
        }
    };
    let pic = p.clone();
    view! {
        <button class="bare vid" data-camera=p.camera.clone() data-id=p.id data-hour=hour aria-current=move || on.get().then_some("true") aria-label=label on:click=move |_| open.run(v.clone())>
            <span class="pic">
                <VidPic ctx=d.ctx p=pic />
                {move || is_open.then(|| if live.get() { view! { <span class="flag rec">{w().day.recording}</span> } } else { view! { <span class="flag">{w().day.end_missing}</span> } })}
                <span class="go">{icon::play()}</span>
            </span>
            <span class="cap">
                <span class="when"><b>{time}</b>{(!is_open).then(|| view! { <span class="len">{minutes(secs)}</span> })}</span>
                <Show when=move || place.get()><span translate="no">{name}</span></Show>
                {(!seen.is_empty()).then(|| view! { <span>{seen}</span> })}
            </span>
        </button>
    }
}

/// The day's videos, by hour. `place`: with the camera's name under each.
#[component]
pub(super) fn Videos(
    d: DayVideos,
    camera: Signal<Option<String>>,
    playing: Signal<Option<(String, String)>>,
    open: Callback<Vid>,
    all: Callback<()>,
    /// the page says above who is offline
    #[prop(optional)]
    said: bool,
) -> impl IntoView {
    let ctx = d.ctx;
    let place = Signal::derive(move || camera.with(Option::is_none) && d.home.info.with(|s| s.cameras.iter().filter(|c| !c.pending).count() > 1));
    let list = Memo::new(move |_| {
        let v = camera.with(|c| d.of(c.as_deref()));
        d.whole.with(|w| groups(&v, w, if d.is_today() { NEWEST } else { 0 }))
    });
    let hours = Memo::new(move |_| list.with(|g| g.iter().map(|g| g.hour).collect::<Vec<_>>()));
    let news = Memo::new(move |_| camera.with(|c| d.news(c.as_deref())));
    // whose videos may be missing: "Bedroom has been offline since 10:24"
    let missing = move || {
        if said || !d.is_today() || !ctx.connected.get() || d.home.offline() {
            return vec![];
        }
        let tz = d.tz();
        d.home.info.with(|s| {
            let off = s.cameras.iter().filter(|c| !c.pending && !c.online && !c.settings.retired && c.seen > 0 && camera.with(|x| x.as_ref().is_none_or(|x| *x == c.id)));
            off.map(|c| fill(w().day.nothing_from_since_its_offline, &[("name", &c.name), ("time", &since(c.seen, &tz))])).collect::<Vec<_>>()
        })
    };
    let failed = move || {
        let names: Vec<String> = d.failed.with(|f| f.iter().filter(|id| camera.with(|c| c.as_ref().is_none_or(|c| c == *id))).map(|id| d.name_of(id)).collect());
        (!names.is_empty()).then(|| {
            view! {
                <p class="listnote">{fill(w().day.the_videos_of_didnt_load, &[("name", &and(&names))])}<button class="quiet" on:click=move |_| d.read(true)>{w().shared.try_again}</button></p>
            }
        })
    };
    let empty = move || {
        let day = day_label(d.day.get(), &d.tz(), ctx.now.get(), true);
        let from = camera.get().map(|c| d.name_of(&c));
        let title = match (&from, d.is_today()) {
            (Some(n), true) => fill(w().day.no_videos_from_yet_today, &[("n", &n)]),
            (None, true) => w().day.no_videos_yet_today.into(),
            (Some(n), false) => fill(w().day.no_videos_from_on, &[("n", &n), ("day", &day)]),
            (None, false) => fill(w().day.no_videos_on, &[("day", &day)]),
        };
        let line = if d.is_today() { w().day.a_video_is_kept_when } else { w().day.nothing_moved_or_they_were };
        view! {
            <div class="empty">
                <h3 id="list-empty" tabindex="-1">{title}</h3>
                <p>{line}</p>
                {from.is_some().then(|| view! { <button class="secondary" on:click=move |_| all.run(())>{w().day.all_cameras}</button> })}
            </div>
        }
    };
    let group = move |hour: Option<usize>| {
        let g = Memo::new(move |_| list.with(|l| l.iter().find(|g| g.hour == hour).cloned()));
        let more = move || g.with(|g| g.as_ref().map_or(0, |g| g.more));
        let show = move || g.with(|g| g.as_ref().map_or_default(|g| g.shown.clone()));
        view! {
            <section class="hour" id=hour.map(|h| format!("hour-{h}"))>
                {hour.map(|h| view! {
                    <h3>
                        <span>{move || hour_label(h)}</span>
                        {move || (more() > 0).then(|| view! {
                            <button class="quiet" aria-label=fill(w().day.more_from, &[("value", &more()), ("time", &hour_label(h))]) on:click=move |_| { d.open_hour(h); focus_soon(format!("#hour-{h} .vid")); }>{fill(w().day.more, &[("value", &more())])}</button>
                        })}
                    </h3>
                })}
                <div class="vids">
                    <For each=show key=|v| (v.p.camera.clone(), v.p.id.clone(), v.p.rev, v.p.open) let:v>
                        <VidCard d=d v=v place=place playing=playing open=open />
                    </For>
                </div>
            </section>
        }
    };
    let shapes = || (0..6).map(|_| view! { <div class="vid"><span class="pic sk"></span><span class="cap"><i class="sk"></i></span></div> }).collect_view();
    view! {
        {move || (news.get() > 0).then(|| {
            let n = news.get();
            let template = if crate::locales::lang().one(n as i64) { w().day.new_one } else { w().day.new_other };
            view! { <button class="secondary news" on:click=move |_| { d.show_news(); util::window().scroll_to_with_x_and_y(0.0, 0.0); }>{fill(template, &[("value", &videos(n, false))])}</button> }
        })}
        {move || missing().into_iter().map(|w| view! { <p class="listnote">{w}</p> }).collect_view()}
        {failed}
        {move || match d.state.get() {
            Load::Loading => view! { <div class="vids" aria-hidden="true">{shapes()}</div> }.into_any(),
            Load::Lost => view! { <div class="empty"><h3>{w().day.not_connected}</h3><p>{w().day.the_videos_show_when_the}</p></div> }.into_any(),
            Load::Failed(e) => view! {
                <div class="empty"><h3>{w().day.the_videos_didnt_load}</h3><p>{e}</p><button class="secondary" on:click=move |_| d.read(true)>{w().shared.try_again}</button></div>
            }.into_any(),
            Load::Ready => view! {
                {move || hours.with(Vec::is_empty).then(empty)}
                <For each=move || hours.get() key=|h| *h let:h>{group(h)}</For>
            }.into_any(),
        }}
    }
}

/// Put focus on a video's picture, if it's on the page.
pub(super) fn focus_vid(p: &Recording) -> bool {
    focus(&vid_sel(p))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vid(camera: &str, start: Ms, hour: usize, peak: f32) -> Vid {
        let p = Recording {
            id: format!("p{start}"),
            home_id: "s".into(),
            camera: camera.into(),
            start,
            end: start + 5000,
            open: false,
            rev: 1,
            kind: "motion".into(),
            peak_pct: peak,
            moving_frames: 10,
            boxes: vec![],
            picture: None,
            codec: None,
            width: 1280,
            height: 720,
            video_end: None,
            recognition: None,
        };
        Vid { p, hour, time: String::new() }
    }

    /// Newest first: `n` videos in each hour, one a minute, from two cameras.
    fn day(hours: &[(usize, usize)]) -> Vec<Vid> {
        let mut v: Vec<Vid> = hours.iter().flat_map(|&(h, n)| (0..n).map(move |i| vid(if i % 2 == 0 { "a" } else { "b" }, (h * 60 + i) as Ms * 60_000, h, i as f32))).collect();
        v.sort_by_key(|v| std::cmp::Reverse(v.p.start));
        v
    }

    #[test]
    fn a_day_with_few_shows_them_all() {
        let g = groups(&day(&[(9, 6), (3, 6)]), &HashMap::new(), NEWEST);
        assert_eq!((g.len(), g[0].hour, g[0].shown.len(), g[0].more), (1, None, 12, 0));
        assert!(groups(&[], &HashMap::new(), NEWEST).is_empty());
    }

    #[test]
    fn an_hour_shows_its_best_and_the_newest_are_always_there() {
        let v = day(&[(13, 2), (12, 20), (9, 5)]);
        let g = groups(&v, &HashMap::new(), NEWEST);
        assert_eq!(g.iter().map(|g| (g.hour, g.shown.len(), g.more)).collect::<Vec<_>>(), [(Some(13), 2, 0), (Some(12), 4, 16), (Some(9), 3, 2)]);
        // the newest six of the day: the two of 13:00 and four of 12:00
        assert_eq!(g[1].shown, v[2..6]);
        // in order of time, both cameras
        assert!(g[2].shown.windows(2).all(|w| w[0].p.start > w[1].p.start));
        assert!(["a", "b"].iter().all(|c| g[2].shown.iter().any(|v| v.p.camera == *c)));
        // a finished day picks everywhere
        assert_eq!(groups(&v, &HashMap::new(), 0)[1].shown.len(), PICKS);
        // an hour opened is whole
        assert_eq!(groups(&v, &HashMap::from([(12, WHOLE)]), NEWEST)[1].shown.len(), 20);
    }

    #[test]
    fn the_picture_shows_what_moved() {
        let mut p = vid("a", 0, 0, 1.0).p;
        p.boxes = vec![[0.8, 0.8, 0.9, 0.95]];
        let [x, y, w, h] = crop(&p);
        assert!(x <= 0.8 && x + w >= 0.9 && y <= 0.8 && y + h >= 0.95 && x + w <= 1.0 + 1e-9 && y + h <= 1.0 + 1e-9);
        // a tall picture in a wide frame, its whole width
        (p.width, p.height, p.boxes) = (720, 1280, vec![[0.1, 0.4, 0.9, 0.5]]);
        let [_, y, w, h] = crop(&p);
        assert!(w > 0.99 && h < 0.4 && y <= 0.45 && y + h >= 0.45);
    }
}
