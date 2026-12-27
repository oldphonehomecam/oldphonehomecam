//! A camera, live or on a day (docs/design/02-day.md): the stage (live video, or a video) with the two
//! lines under it that say what it shows and what can be done, and the day (day.rs) that goes with
//! it. Its settings are a screen of their own (settings.rs).

#![allow(clippy::large_types_passed_by_value, reason = "V is a Copy handle of signals, moved into each closure")]

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use leptos::prelude::*;
use leptos::task::spawn_local;
use proto::{Action, Camera, Kind, Ms, Period, Piece, Query};
use wasm_bindgen::{JsCast, JsValue};

use super::day::{Chips, DayStrip, DayVideos, Hours, Load, Vid, Videos, day_ms, focus_vid, recording, seen_words};
use super::health::{computer_offline, offline_words, plan_ended};
use super::parts::{Ask, Header, cap, since};
use super::playbar::{PlayBar, fill_screen};
use super::settings::{CamSettings, Gone};
use super::talk::Talk;
use super::time::{DAY, day_label, hm, midnight, recap_file, stamp};
use super::{Ctx, HomeCtx, Want, blob_url, focus_soon, icon, reason, replace_url, saved, visible};
use crate::client::Client;
use crate::layer::Layer;
use crate::player::{FULL, Player, mime_of};
use crate::util::{self, Res};

/// A live segment waiting for the player: (is the init segment, its bytes).
type Segment = (bool, Vec<u8>);

/// What the stage shows.
#[derive(Clone, PartialEq, Debug)]
enum Mode {
    Idle,
    Live,
    /// one of the day's videos, still: nobody asked to play it yet
    Still(Period),
    Past(Period),
    /// the camera's own film of the day starting then (its home computer made it)
    Summary(Ms),
}

/// A message on the picture: title, line, and whether "Try again" helps.
#[derive(Clone, PartialEq, Eq, Debug)]
struct Note {
    title: String,
    line: String,
    retry: bool,
}

fn note(title: impl Into<String>, line: impl Into<String>, retry: bool) -> Note {
    Note { title: title.into(), line: line.into(), retry }
}

/// What waits for the connection.
const NOT_CONNECTED: &str = "Not connected";

/// A video's job: its busy label, its message line (tone "ok", "err", or "" while working), and
/// whether a file waits for "Share now".
#[derive(Clone, PartialEq, Eq, Debug, Default)]
struct Job {
    busy: &'static str,
    line: String,
    tone: &'static str,
    ready: bool,
}

/// The camera's film of a day: its day, picture (hash, and object URL once loaded) and video (hash).
#[derive(Clone, PartialEq, Eq, Debug)]
struct Sum {
    day: Ms,
    pic: Option<String>,
    url: Option<String>,
    video: Option<String>,
}

/// How the camera view moves between screens; the page keeps the history (mod.rs).
#[derive(Clone, Copy)]
pub(super) struct Nav {
    pub settings: RwSignal<bool>,
    /// what Back leads to
    pub label: Signal<String>,
    /// the camera shown now
    pub at: StoredValue<String>,
    pub back: Callback<()>,
    pub open_settings: Callback<()>,
    pub close_settings: Callback<()>,
    /// the camera was removed, or moved to another home
    pub gone: Callback<Gone>,
}

/// The view's state; its methods are what its controls do.
#[derive(Clone, Copy)]
struct V {
    ctx: Ctx,
    home: HomeCtx,
    /// the home's id: its own, to stop live video with when the page goes and `home` before it
    site: StoredValue<String>,
    /// the camera on the stage
    id: RwSignal<String>,
    /// the list under it shows every camera's videos
    all: RwSignal<bool>,
    /// none once it was removed
    cam: Memo<Option<Camera>>,
    name: Memo<String>,
    d: DayVideos,
    at: StoredValue<String>,
    mode: RwSignal<Mode>,
    /// the video shows a frame (else the poster picture)
    frame: RwSignal<bool>,
    /// over 1 s without the first frame
    slow: RwSignal<bool>,
    ended: RwSignal<bool>,
    note: RwSignal<Option<Note>>,
    /// the past video's length, s
    len: RwSignal<Option<i64>>,
    /// the picture of the past video or summary on the stage
    poster: RwSignal<Option<String>>,
    /// live was on when it paused (page hidden, connection lost, settings open)
    resume: StoredValue<bool>,
    sum: RwSignal<Option<Sum>>,
    /// Delete asks
    confirm: Layer,
    jobs: RwSignal<HashMap<String, Job>>,
    /// files ready to share, by row
    files: StoredValue<HashMap<String, Vec<JsValue>>, LocalStorage>,
    /// the summary video's object URL
    sum_video: StoredValue<Option<String>>,
    video: NodeRef<leptos::html::Video>,
    stage: NodeRef<leptos::html::Div>,
    player: StoredValue<Option<Rc<Player>>, LocalStorage>,
    /// a newer playback ends an older one
    epoch: StoredValue<u32>,
    /// the camera and day whose film was asked for
    sum_of: StoredValue<Option<(String, Ms)>>,
    /// the pieces of the video on the stage, by hash: saving it doesn't fetch them again
    here: StoredValue<HashMap<String, Rc<[u8]>>, LocalStorage>,
    /// what to show once the day's list is here
    then: StoredValue<Option<Then>>,
}

/// What to show of a day once its list is here: a video, playing or still; or the camera's newest.
#[derive(Clone, PartialEq, Eq, Debug)]
enum Then {
    Video(String, bool),
    Newest,
}

/// The browser asks to save data.
fn save_data() -> bool {
    util::get(&util::get(&util::window().navigator(), "connection"), "saveData").as_bool() == Some(true)
}

fn doc() -> web_sys::Document {
    util::window().document().expect("a document")
}

/// a recording is fetched this far ahead of where it plays, s (less where it doesn't fit)
const AHEAD: f64 = 60.0;

/// How a recording's piece is.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Got {
    No,
    /// fetched, and not seen in the player yet (or never: it doesn't play)
    Sent,
    Here,
}

/// A recording's pieces on its own clock, from 0:00.
struct Clip {
    /// from, to, s
    at: Vec<(f64, f64)>,
    got: Vec<Got>,
    ahead: f64,
}

impl Clip {
    fn new(chunks: &[Piece]) -> Self {
        let zero = chunks.first().map_or(0, |c| c.t0);
        let secs = |t: Ms| (t - zero) as f64 / 1000.0;
        Self { at: chunks.iter().map(|c| (secs(c.t0), secs(c.t1))).collect(), got: (0..chunks.len()).map(|i| if i == 0 { Got::Sent } else { Got::No }).collect(), ahead: AHEAD }
    }

    fn secs(&self) -> f64 {
        self.at.iter().map(|a| a.1).fold(1.0, f64::max)
    }

    /// The piece to fetch next, for a video at `now`: the one playing, then those up to `ahead`.
    fn next(&mut self, now: f64, has: impl Fn(f64) -> bool) -> Option<usize> {
        for (a, g) in self.at.iter().zip(&mut self.got) {
            // one the browser let go is fetched again once it's near
            *g = match (*g, has(f64::midpoint(a.0, a.1))) {
                (_, true) => Got::Here,
                (Got::Here, false) => Got::No,
                (g, false) => g,
            };
        }
        let here = self.at.iter().position(|a| now < a.1).unwrap_or(self.at.len() - 1);
        let i = (here..self.at.len()).take_while(|&i| i == here || self.at[i].0 < now + self.ahead).find(|&i| self.got[i] == Got::No);
        // the pieces' times are the camera's clock, only close to the video's: when the piece
        // that should play now came and doesn't, it's in the one before
        let before = here.checked_sub(1).filter(|&b| self.got[here] != Got::No && !has(now) && self.got[b] == Got::No);
        let i = before.or(i)?;
        self.got[i] = Got::Sent;
        Some(i)
    }

    /// Put a piece in the player, letting others go when it's full.
    async fn put(&mut self, pl: &Player, bytes: &[u8]) -> Res<()> {
        let mut made_room = false;
        loop {
            match pl.append(bytes).await {
                Err(e) if e == FULL && self.ahead > 4.0 => {
                    // room was made, and it's still full: less ahead from now on
                    if made_room {
                        self.ahead /= 2.0;
                    }
                    pl.make_room(self.room_end(pl.now())).await;
                    made_room = true;
                }
                r => return r,
            }
        }
    }

    /// Where the first piece past `ahead` starts: what stays is whole pieces.
    fn room_end(&self, now: f64) -> f64 {
        self.at.iter().map(|a| a.0).find(|&from| from >= now + self.ahead).unwrap_or(f64::INFINITY)
    }

    /// Its last piece can play.
    fn end_is_here(&self, has: impl Fn(f64) -> bool) -> bool {
        self.at.last().is_none_or(|a| has(f64::midpoint(a.0, a.1)))
    }
}

impl V {
    fn tz(self) -> String {
        self.home.site.with_untracked(|s| s.tz.clone())
    }

    fn home_name(self) -> String {
        self.home.site.with_untracked(|s| s.name.clone())
    }

    fn site(self) -> String {
        self.site.get_value()
    }

    fn client(self) -> Option<Rc<Client>> {
        self.ctx.client.get_untracked()
    }

    /// The view is still there: async work checks this after a wait, as the view may have closed.
    fn alive(self) -> bool {
        self.epoch.try_get_value().is_some()
    }

    /// When live can't be watched now, said on the picture: what, and what to do.
    fn blocked(self) -> Option<Note> {
        let name = self.name.get();
        let Some((online, retired, seen)) = self.cam.with(|c| c.as_ref().map(|c| (c.online, c.settings.retired, c.seen))) else {
            return Some(note(format!("{name} was removed"), "", false));
        };
        let tz = self.tz();
        if self.ctx.starting.get() {
            Some(note("Connecting…", "", false))
        } else if !self.ctx.connected.get() {
            Some(note(NOT_CONNECTED, "Live comes back when the connection is back.", false))
        } else if plan_ended(self.ctx).is_some() {
            Some(note(if util::in_app() { "Live video is off for this account" } else { "Live video is off since your plan ended" }, "Its videos below play as before.", false))
        } else if self.ctx.quota_hit.get() {
            Some(note("This month's viewing is used up", format!("Pictures and videos are back on {}. The cameras go on recording.", super::health::next_month(self.ctx)), false))
        } else if online {
            None
        } else if let Some((at, _)) = computer_offline(self.ctx, self.home) {
            let at = if at > 0 { format!(" since {}", since(at, &tz)) } else { String::new() };
            Some(note(format!("The home computer has been offline{at}"), "Check that it's on and has internet. Videos kept in the cloud play as before.", false))
        } else if retired {
            Some(note(format!("{name} is put away"), "Its videos below play as before.", false))
        } else if seen <= 0 {
            Some(note(format!("{name} hasn't connected yet"), "Check that it's on and on the Wi-Fi, with the camera started.", false))
        } else {
            let id = self.id.get();
            let words = self.home.health.with(|h| h.as_ref().and_then(|h| h.cameras.iter().find(|c| c.id == id).map(offline_words)));
            let line = words.map_or_default(|(why, todo)| format!("{todo} {why}"));
            Some(note(format!("Offline since {}", since(seen, &tz)), line, false))
        }
    }

    /// Live may start now (by itself: `auto`, which also respects the browser saving data).
    fn can_live(self, auto: bool) -> bool {
        untrack(|| self.blocked()).is_none() && visible() && !(auto && save_data())
    }

    /// The picture's message, and whether the picture dims under it.
    fn message(self) -> Option<(Note, bool)> {
        if let Some(n) = self.note.get() {
            return Some((n, true));
        }
        let (frame, slow) = (self.frame.get(), self.slow.get());
        match self.mode.get() {
            Mode::Idle if !self.d.is_today() => {
                let none = self.d.state.get() == Load::Ready;
                none.then(|| (note(format!("No videos from {} on {}", self.name.get(), day_label(self.d.day.get(), &self.tz(), self.ctx.now.get(), true)), "", false), true))
            }
            Mode::Idle => Some((self.blocked().unwrap_or_else(|| note("Pick a video below, or watch live.", "", false)), true)),
            Mode::Live => (!frame && slow).then(|| (note(format!("Connecting to {}…", self.name.get()), "", false), true)),
            Mode::Past(_) if !frame => slow.then(|| (note("Loading the video…", "", false), true)),
            Mode::Still(_) | Mode::Past(_) | Mode::Summary(_) => None,
        }
    }

    /// What the stage shows, in a line: its strong part, and the rest.
    fn shows(self) -> (String, String) {
        let tz = self.tz();
        match self.mode.get() {
            Mode::Live if self.frame.get() => ("Live".into(), String::new()),
            Mode::Live => (String::new(), "Connecting…".into()),
            Mode::Still(p) | Mode::Past(p) => {
                let mut rest = vec![];
                if p.open {
                    rest.push(if recording(self.d, &p) { "recording".into() } else { "the end is missing".to_string() });
                }
                rest.extend(Some(seen_words(&p)).filter(|s| !s.is_empty()));
                (
                    hm(p.start, &tz),
                    rest.iter().fold(String::new(), |mut all, w| {
                        all.push_str(" · ");
                        all.push_str(w);
                        all
                    }),
                )
            }
            Mode::Summary(_) => ("The day in 10 seconds".into(), String::new()),
            Mode::Idle => (String::new(), String::new()),
        }
    }

    /// The video on the stage.
    fn video_on(self) -> Option<Period> {
        self.mode.with(|m| if let Mode::Still(p) | Mode::Past(p) = m { Some(p.clone()) } else { None })
    }

    /// The camera whose videos the list shows: none, all of them.
    fn listed(self) -> Option<String> {
        if self.all.get() { None } else { Some(self.id.get()) }
    }

    /// The address follows what shows, without a new step.
    fn follow_address(self) {
        let today = untrack(|| self.d.is_today());
        let w = Want {
            camera: self.id.get_untracked(),
            day: (!today).then(|| stamp(self.d.day.get_untracked(), &self.tz(), false)),
            video: untrack(|| self.video_on()).map(|p| p.id),
            all: self.all.get_untracked(),
            settings: false,
            play: false,
        };
        self.at.set_value(w.camera.clone());
        replace_url(&w.url());
    }

    /// Another camera on the stage, the day and the list as they are.
    fn turn_to(self, camera: &str) {
        if self.id.get_untracked() != camera {
            self.stop_live(false);
            self.id.set(camera.into());
        }
    }

    /// A video of the list: on the stage, playing (or still, `!play`).
    fn show_video(self, v: Vid, play: bool) {
        self.turn_to(&v.p.camera);
        self.d.reveal(&v);
        if play {
            self.play(v.p, false);
        } else {
            self.stop_live(false);
            self.reset(Mode::Still(v.p.clone()));
            self.picture_of(&v.p);
        }
        self.follow_address();
    }

    /// The video beside the one on the stage, from the cameras the list shows.
    fn step(self, later: bool) {
        let Some(p) = untrack(|| self.video_on()) else { return };
        let cam = untrack(|| self.listed());
        if let Some(v) = self.d.beside(&p, cam.as_deref(), later) {
            let sel = super::day::vid_sel(&v.p);
            self.show_video(v, true);
            request_animation_frame(move || {
                if let Some(e) = doc().query_selector(&sel).ok().flatten() {
                    let o = web_sys::ScrollIntoViewOptions::new();
                    o.set_block(web_sys::ScrollLogicalPosition::Nearest);
                    e.scroll_into_view_with_scroll_into_view_options(&o);
                }
            });
        }
    }

    /// The day's list came, or changed: what waited for it.
    fn list_came(self) {
        if self.d.state.get() != Load::Ready {
            return;
        }
        self.d.all.track();
        let Some(then) = self.then.get_value() else {
            // a video deleted elsewhere leaves the stage
            untrack(|| {
                if let Some(p) = self.video_on()
                    && p.start >= self.d.day.get()
                    && p.start < self.d.day.get() + DAY
                    && self.d.fresh_without(&p)
                {
                    self.halt();
                    self.mode.set(Mode::Idle);
                    self.note.set(Some(note("This video was deleted", "", false)));
                }
            });
            return;
        };
        untrack(|| {
            let v = match &then {
                Then::Video(id, _) => self.d.of(None).into_iter().find(|v| v.p.id == *id && v.p.camera == self.id.get()),
                Then::Newest => self.d.of(Some(&self.id.get())).into_iter().next().or_else(|| self.all.get().then(|| self.d.of(None).into_iter().next()).flatten()),
            };
            match (v, &then) {
                (Some(v), then) => {
                    self.then.set_value(None);
                    self.show_video(v, matches!(then, Then::Video(_, true)));
                }
                // kept from last time, it may lack it: the new list says
                (None, _) if !self.d.read_now() => {}
                (None, Then::Video(..)) => {
                    self.then.set_value(None);
                    self.note.set(Some(note("This video is gone", "It was deleted.", false)));
                }
                (None, Then::Newest) => self.then.set_value(None),
            }
        });
    }

    fn picture_of(self, p: &Period) {
        let (mine, pic) = (self.epoch.get_value(), p.picture.clone());
        spawn_local(async move {
            if let (Some(c), Some(h)) = (self.ctx.client_soon().await, pic) {
                let u = self.ctx.pics.url(&c, &h).await;
                if self.epoch.try_get_value() == Some(mine) {
                    self.poster.try_set(u);
                }
            }
        });
    }

    /// The stage starts on something new: what it did stops. The new request's number.
    fn reset(self, mode: Mode) -> u32 {
        self.epoch.update_value(|e| *e += 1);
        // something new on the stage: live paused earlier no longer comes back over it
        self.resume.set_value(false);
        self.player.set_value(None);
        self.here.set_value(HashMap::new());
        if self.confirm.is_open_now() {
            self.confirm.close();
        }
        self.note.set(None);
        for s in [self.frame, self.slow, self.ended] {
            s.set(false);
        }
        self.len.set(None);
        self.poster.set(None);
        self.mode.set(mode);
        let mine = self.epoch.get_value();
        spawn_local(async move {
            util::sleep(1000).await;
            if self.epoch.try_get_value() == Some(mine) {
                self.slow.try_set(true);
            }
        });
        mine
    }

    /// Stop loading and playing; the last frame stays.
    fn halt(self) {
        self.epoch.try_update_value(|e| *e += 1);
        if let Some(v) = self.video.try_get_untracked().flatten() {
            let _ = v.pause();
        }
    }

    fn stop_live(self, by_hand: bool) {
        if self.mode.try_get_untracked() != Some(Mode::Live) {
            return;
        }
        if let (Some(c), Some(id)) = (self.ctx.client.try_get_untracked().flatten(), self.id.try_get_untracked()) {
            c.watch(&self.site(), &id, None);
        }
        self.halt();
        self.mode.set(Mode::Idle);
        if by_hand {
            self.note.set(None);
            self.ctx.frame.say("Live stopped.", false);
        }
    }

    /// Live video: the camera's fragments, rebuilt from their parts and appended in order, until
    /// stopped or the video stops coming.
    fn start_live(self) {
        let (Some(c), Some(video)) = (self.client(), self.video.get_untracked()) else { return };
        let mine = self.reset(Mode::Live);
        let queue: Rc<RefCell<Vec<Segment>>> = Rc::default();
        let partial: Rc<RefCell<Vec<u8>>> = Rc::default();
        let last = Rc::new(Cell::new(util::mono()));
        let (q, l) = (queue.clone(), last.clone());
        let mut init_flag = false;
        c.watch(
            &self.site(),
            &self.id.get_untracked(),
            Some(Box::new(move |h, payload| {
                l.set(util::mono());
                let mut b = partial.borrow_mut();
                if h.off == 0 {
                    b.clear();
                    init_flag = h.init;
                } else if b.len() as u64 != h.off {
                    b.clear(); // lost a part: wait for the next fragment
                    return;
                }
                b.extend_from_slice(payload);
                if b.len() as u64 >= h.total {
                    q.borrow_mut().push((init_flag, std::mem::take(&mut *b)));
                }
            })),
        );
        let name = self.name.get_untracked();
        spawn_local(async move {
            let mut opened = false;
            let began = util::mono();
            while self.epoch.try_get_value() == Some(mine) {
                // a frozen picture must not pass for a quiet room
                let quiet = util::mono() - last.get();
                let why = if c.closed.get() {
                    Some(note(NOT_CONNECTED, "Live comes back when the connection is back.", false))
                } else if opened && quiet > 8.0 {
                    // our server ends it after half an hour, outside the home
                    let long = !self.ctx.lan.get_untracked() && util::mono() - began > 1_780.0;
                    Some(if long { note("Live stops after 30 minutes", format!("{name} is fine."), true) } else { note("The picture stopped", format!("Nothing from {name} for 8 seconds."), true) })
                } else if !opened && quiet > 20.0 {
                    Some(note(format!("{name} sends no live video"), "It's connected, but nothing came for 20 seconds.", true))
                } else {
                    None
                };
                if let Some(n) = why {
                    self.stop_live(false);
                    if c.closed.get() {
                        self.resume.set_value(true);
                    } else {
                        self.ctx.frame.say(format!("{}. {}", n.title, n.line), true);
                    }
                    self.note.set(Some(n));
                    break;
                }
                let items: Vec<Segment> = std::mem::take(&mut *queue.borrow_mut());
                for (is_init, bytes) in items {
                    if is_init {
                        let Some(mime) = mime_of(&bytes) else { continue };
                        let pl = Player::open(&video, &mime).await;
                        if let Ok(pl) = &pl {
                            let _ = pl.append(&bytes).await;
                        }
                        if self.epoch.try_get_value() != Some(mine) {
                            return;
                        }
                        match pl {
                            Ok(pl) => {
                                self.player.set_value(Some(Rc::new(pl)));
                                opened = true;
                            }
                            Err(e) => {
                                self.stop_live(false);
                                self.note.set(Some(past_error(&e, &name)));
                                return;
                            }
                        }
                    } else if opened && let Some(pl) = self.player.try_get_value().flatten() {
                        let _ = pl.append(&bytes).await;
                    }
                }
                if opened && let Some(pl) = self.player.try_get_value().flatten() {
                    pl.follow().await;
                }
                util::sleep(100).await;
            }
        });
    }

    /// "Watch live": now, whatever day the list showed.
    fn go_live(self) {
        let today = untrack(|| self.d.today());
        if self.d.day.get_untracked() != today {
            self.d.day.set(today);
        }
        self.then.set_value(None);
        self.start_live();
        self.follow_address();
    }

    /// "Try again": the video again, else live.
    fn retry(self) {
        match self.mode.get_untracked() {
            Mode::Past(p) => self.play(p, true),
            _ => self.start_live(),
        }
    }

    /// A period's pieces, in order.
    async fn pieces(self, c: &Client, p: &Period) -> Res<Vec<Piece>> {
        let site = self.site.try_get_value().ok_or("disconnected")?;
        let mut v: Vec<Piece> = c.query(Query::PeriodPieces { site, camera: p.camera.clone(), period: p.id.clone() }).await?;
        v.sort_by_key(|x| x.seq);
        Ok(v)
    }

    /// Play a period on the stage (`again`: even if it is the one already there).
    fn play(self, p: Period, again: bool) {
        if !again && self.mode.with_untracked(|m| matches!(m, Mode::Past(q) if q.id == p.id)) {
            return;
        }
        // tried again (the connection came back): from where it was
        let from = if again && self.frame.get_untracked() { self.video.get_untracked().map_or(0.0, |v| v.current_time()) } else { 0.0 };
        self.stop_live(false);
        let mine = self.reset(Mode::Past(p.clone()));
        let name = self.name.get_untracked();
        self.picture_of(&p);
        spawn_local(async move {
            let r = self.load_past(&p, mine, from).await;
            if self.epoch.try_get_value() == Some(mine)
                && let Err(e) = r
            {
                let n = past_error(&e, &name);
                self.ctx.frame.say(n.title.clone(), true);
                self.note.try_set(Some(n));
            }
        });
    }

    /// Play a period from `from`: its first piece, then those around where it plays, wherever the
    /// person goes in it, until something else is on the stage.
    async fn load_past(self, p: &Period, mine: u32, from: f64) -> Res<()> {
        let (Some(c), Some(v)) = (self.ctx.client_soon().await, self.video.try_get_untracked().flatten()) else { return Err("disconnected".into()) };
        let pieces = self.pieces(&c, p).await?;
        let (init, chunks) = pieces.split_first().ok_or("this period has no video")?;
        let keep = move |hash: &str, b: &[u8]| {
            if self.epoch.try_get_value() == Some(mine) {
                self.here.try_update_value(|h| h.insert(hash.to_string(), Rc::from(b)));
            }
        };
        let init = {
            let b = c.fetch(&init.hash).await?;
            keep(&init.hash, &b);
            b
        };
        let mime = mime_of(&init).or_else(|| p.codec.as_ref().map(|c| format!("video/mp4; codecs=\"{c}\""))).ok_or("unknown codec")?;
        let current = move || self.epoch.try_get_value() == Some(mine);
        let first = c.fetch(&chunks.first().ok_or("this period has no video")?.hash).await?;
        if !current() {
            return Ok(());
        }
        keep(&chunks[0].hash, &first);
        let mut clip = Clip::new(chunks);
        if !p.open {
            self.len.try_set(Some((clip.secs() as i64).max(1)));
        }
        let pl = Rc::new(Player::open(&v, &mime).await?);
        pl.append(&init).await?;
        self.player.set_value(Some(pl.clone()));
        pl.start_at_zero(&init, &first);
        pl.append(&first).await?;
        pl.set_length(clip.secs()).await;
        pl.seek_start();
        if from > 0.0 {
            pl.go(from);
        }
        while current() {
            let now = pl.now();
            if let Some(i) = clip.next(now, |t| pl.has(t)) {
                let b = c.fetch(&chunks[i].hash).await?;
                keep(&chunks[i].hash, &b);
                if current() {
                    clip.put(&pl, &b).await?;
                }
                continue;
            }
            // nothing more to fetch for here: over a hole in the recording, if it's in one
            // (it stops a hair before what it has ends)
            if !pl.has(now + 0.15)
                && now + 0.5 < clip.secs()
                && let Some(t) = pl.next_after(now)
            {
                pl.go(t);
            }
            if clip.end_is_here(|t| pl.has(t)) && !pl.finished() {
                pl.finish();
            }
            util::sleep(150).await;
        }
        Ok(())
    }

    fn play_summary(self) {
        let Some(s) = self.sum.get_untracked() else { return };
        if self.mode.get_untracked() == Mode::Summary(s.day) {
            return;
        }
        self.stop_live(false);
        let mine = self.reset(Mode::Summary(s.day));
        self.poster.set(s.url.clone());
        if s.video.is_none() {
            return;
        }
        spawn_local(async move {
            let r = self.summary_url().await;
            if self.epoch.try_get_value() != Some(mine) {
                return;
            }
            match (r, self.video.get_untracked()) {
                (Ok(u), Some(v)) => {
                    v.set_src(&u);
                    util::play(&v);
                }
                (Err(e), _) => self.note.set(Some(past_error(&e, &self.name.get_untracked()))),
                _ => {}
            }
        });
    }

    /// The summary video as a file.
    async fn summary_bytes(self, hash: &str, day: Ms) -> Res<Vec<u8>> {
        let mp4 = self.client().ok_or("disconnected")?.fetch(hash).await?;
        Ok(saved::camera_recap(mp4, day, &self.name.get_untracked(), &self.home_name(), &self.tz()))
    }

    /// The summary video, as an object URL (fetched once).
    async fn summary_url(self) -> Res<String> {
        if let Some(u) = self.sum_video.try_get_value().flatten() {
            return Ok(u);
        }
        let (hash, day) = self.sum.try_with_untracked(|s| s.as_ref().and_then(|s| Some((s.video.clone()?, s.day)))).flatten().ok_or("this period has no video")?;
        let u = blob_url(&self.summary_bytes(&hash, day).await?, "video/mp4").ok_or("cannot make the file")?;
        self.sum_video.try_set_value(Some(u.clone()));
        Ok(u)
    }

    /// The camera's own film of the day, if its home computer made one.
    fn read_summary(self) {
        let (camera, d) = (self.id.get(), self.d.day.get());
        if self.sum_of.with_value(|s| s.as_ref().is_some_and(|s| s.0 == camera && s.1 == d)) {
            return;
        }
        let Some(c) = self.client() else { return };
        self.sum_of.set_value(Some((camera.clone(), d)));
        self.sum.set(None);
        if let Some(u) = self.sum_video.get_value() {
            let _ = web_sys::Url::revoke_object_url(&u);
            self.sum_video.set_value(None);
        }
        let q = Query::Recaps { site: self.site(), camera: camera.clone(), from: d, to: d + DAY / 2 };
        spawn_local(async move {
            let pieces: Vec<Piece> = match c.query(q).await {
                Ok(p) => p,
                Err(e) => return leptos::logging::log!("day recap: {e}"),
            };
            // the newest build of each
            let newest = |k: Kind| pieces.iter().filter(|p| p.kind == k).max_by_key(|p| p.seq).map(|p| p.hash.clone());
            let (pic, video) = (newest(Kind::Recap), newest(Kind::RecapVideo));
            if pic.is_none() && video.is_none() {
                return;
            }
            let url = match &pic {
                Some(h) => self.ctx.pics.url(&c, h).await,
                None => None,
            };
            if self.sum_of.try_with_value(|s| s.as_ref().is_some_and(|s| s.0 == camera && s.1 == d)) == Some(true) {
                self.sum.set(Some(Sum { day: d, pic, url, video }));
            }
        });
    }

    /// Another day: live ends, and that day's newest video of the camera waits on the stage. Today:
    /// live.
    fn set_day(self, to: Ms) {
        let today = untrack(|| self.d.today());
        let to = to.min(today);
        if to == self.d.day.get_untracked() {
            return;
        }
        self.stop_live(false);
        self.halt();
        self.reset(Mode::Idle);
        self.d.day.set(to);
        if to == today && self.can_live(true) {
            self.start_live();
        } else if to != today {
            self.then.set_value(Some(Then::Newest));
        }
        self.follow_address();
        focus_soon(".camview .week [aria-current]");
    }

    /// A camera of the row, or all of them. A camera takes the stage; all only changes the list.
    fn choose(self, camera: Option<String>) {
        let Some(camera) = camera else {
            self.all.set(true);
            return self.follow_address();
        };
        self.all.set(false);
        if self.id.get_untracked() != camera {
            self.turn_to(&camera);
            self.halt();
            self.reset(Mode::Idle);
            if untrack(|| self.d.is_today()) {
                if self.can_live(true) {
                    self.start_live();
                }
            } else {
                self.then.set_value(Some(Then::Newest));
                untrack(|| self.list_came());
            }
        }
        self.follow_address();
    }

    /// A reply's error, as the end of "Couldn't save: …".
    fn why(self, e: &str) -> String {
        if e.contains("no video") {
            "this video is gone".into()
        } else if e.contains("agent is offline") {
            "it's kept at home, and the home computer is offline".into()
        } else if e.contains("camera, which is offline") {
            format!("it's kept on {}, which is offline", self.name.try_get_untracked().unwrap_or_else(|| "the camera".into()))
        } else if e.contains("did not arrive") {
            "part of it didn't arrive".into()
        } else if e.contains("cannot make") {
            "the file couldn't be made".into()
        } else {
            reason(e)
        }
    }

    fn job(self, id: &str, f: impl FnOnce(&mut Job)) {
        self.jobs.try_update(|j| f(j.entry(id.to_string()).or_default()));
    }

    /// A job ended well: its line for a while (`text`), and said.
    fn done(self, id: &str, text: &'static str, say: String) {
        self.job(id, |j| *j = Job { line: text.into(), tone: "ok", ..Job::default() });
        self.ctx.frame.say(say, false);
        let id = id.to_string();
        spawn_local(async move {
            util::sleep(4000).await;
            self.jobs.try_update(|j| {
                if j.get(&id).is_some_and(|j| j.line == text) {
                    j.remove(&id);
                }
            });
        });
    }

    /// A job failed: "⚠ Couldn't <what>: <reason>. Try again." on its row, said at once.
    fn failed(self, id: &str, what: &str, e: &str) {
        let line = format!("⚠ Couldn't {what}: {}. Try again.", self.why(e));
        self.ctx.frame.say(line.clone(), true);
        self.job(id, |j| *j = Job { line, tone: "err", ..Job::default() });
    }

    /// A period as one video file, from 0:00; the row counts the pieces fetched.
    async fn video_bytes(self, p: &Period) -> Res<Vec<u8>> {
        let c = self.client().ok_or("disconnected")?;
        let pieces = self.pieces(&c, p).await?;
        let mut bytes = vec![];
        for (i, x) in pieces.iter().enumerate() {
            match self.here.try_with_value(|h| h.get(&x.hash).cloned()).flatten() {
                Some(b) => bytes.extend_from_slice(&b),
                None => bytes.extend(c.fetch(&x.hash).await?),
            }
            self.job(&p.id, |j| j.line = format!("Getting the video ready: {}%", (i + 1) * 100 / pieces.len()));
        }
        if bytes.is_empty() {
            return Err("this period has no video".into());
        }
        // from 0:00 in any player (recorder clips keep their place in the recording)
        let bytes = media::from_zero(&bytes).unwrap_or(bytes);
        Ok(saved::recording(bytes, p, &self.d.name_now(&p.camera), &self.home_name(), &self.tz()))
    }

    fn save(self, p: Period) {
        let time = hm(p.start, &self.tz());
        let file = util::file_name(&self.d.name_now(&p.camera), &stamp(p.start, &self.tz(), true), "mp4");
        self.job(&p.id, |j| *j = Job { busy: "Saving…", line: "Getting the video ready: 0%".into(), ..Job::default() });
        spawn_local(async move {
            match self.video_bytes(&p).await.and_then(|b| blob_url(&b, "video/mp4").ok_or_else(|| "cannot make the file".into())) {
                Ok(url) => {
                    util::save(&url, &file);
                    self.done(&p.id, "Look in your downloads.", format!("The {time} video is in your downloads."));
                    // the download has its copy once it starts
                    util::sleep(60_000).await;
                    let _ = web_sys::Url::revoke_object_url(&url);
                }
                Err(e) => self.failed(&p.id, "save", &e),
            }
        });
    }

    /// Share in two steps: the file is made ("Preparing…"), then "Share now" opens the share
    /// sheet (browsers allow it only right after a tap). `key` names the row ("summary").
    fn share(self, key: String, title: String, make: impl AsyncFnOnce() -> Res<Vec<JsValue>> + 'static) {
        if self.jobs.with_untracked(|j| j.get(&key).is_some_and(|j| j.ready)) {
            let files = self.files.with_value(|f| f.get(&key).cloned().unwrap_or_default());
            spawn_local(async move {
                match util::share(&files, &title).await {
                    Err(e) if !e.contains("Abort") => self.failed(&key, "share", &e),
                    _ => self.job(&key, |j| *j = Job::default()),
                }
            });
            return;
        }
        // made within the last minute: ready at once
        if self.files.with_value(|f| f.contains_key(&key)) {
            self.job(&key, |j| *j = Job { line: "Ready. Tap Share now.".into(), ready: true, ..Job::default() });
            focus_soon(".line2 .share");
            return;
        }
        self.job(&key, |j| *j = Job { busy: "Preparing…", line: "Getting the video ready: 0%".into(), ..Job::default() });
        spawn_local(async move {
            match make().await {
                Ok(f) => {
                    if !self.alive() {
                        return;
                    }
                    self.files.update_value(|m| {
                        m.insert(key.clone(), f);
                    });
                    self.job(&key, |j| *j = Job { line: "Ready. Tap Share now.".into(), ready: true, ..Job::default() });
                    self.ctx.frame.say("The video is ready to share.", false);
                    focus_soon(".line2 .share");
                    util::sleep(60_000).await;
                    self.files.try_update_value(|m| m.remove(&key));
                    self.jobs.try_update(|j| {
                        if j.get(&key).is_some_and(|j| j.ready) {
                            j.remove(&key);
                        }
                    });
                }
                Err(e) => self.failed(&key, "share", &e),
            }
        });
    }

    fn delete(self, p: Period) {
        let Some(c) = self.client() else { return };
        let time = hm(p.start, &self.tz());
        self.job(&p.id, |j| *j = Job { busy: "Deleting…", ..Job::default() });
        let a = Action::DeletePeriod { site: self.site(), camera: p.camera.clone(), period: p.id.clone() };
        spawn_local(async move {
            let r = c.act(a).await;
            if !self.alive() {
                return;
            }
            match r {
                Ok(()) => {
                    self.jobs.update(|j| {
                        j.remove(&p.id);
                    });
                    // the next one takes its place on the stage, still: the older, else the newer
                    let cam = untrack(|| self.listed());
                    let next = self.d.beside(&p, cam.as_deref(), false).or_else(|| self.d.beside(&p, cam.as_deref(), true));
                    self.confirm.close();
                    self.d.gone(&p.camera, &p.id);
                    self.ctx.frame.say(format!("Deleted the {time} video."), false);
                    // the question's step is gone from the history first: else the address written next lands on it
                    for _ in 0..50 {
                        if !self.confirm.is_open_now() {
                            break;
                        }
                        util::sleep(20).await;
                    }
                    if let Some(v) = next {
                        let p = v.p.clone();
                        self.show_video(v, false);
                        request_animation_frame(move || {
                            focus_vid(&p);
                        });
                    } else {
                        self.halt();
                        self.reset(Mode::Idle);
                        self.follow_address();
                        focus_soon("#list-empty");
                    }
                }
                Err(e) => {
                    self.failed(&p.id, "delete", &e);
                    focus_soon(".askbox .keep");
                }
            }
        });
    }
}

/// A video's problem, on the picture.
fn past_error(e: &str, name: &str) -> Note {
    if e.contains("no video") {
        note("This video is gone", "It was deleted to make room. Its picture and time stay.", false)
    } else if e.contains("agent is offline") {
        note("This video is on the home computer", "It plays when the home computer is back.", false)
    } else if e.contains("camera, which is offline") {
        note(format!("This video is on {name}"), format!("{name} is offline. It plays when it's back."), false)
    } else if e.contains("did not arrive") {
        note("Part of this video didn't arrive", "The connection may be slow.", true)
    } else if e == "disconnected" {
        note(NOT_CONNECTED, "The video plays when the connection is back.", false)
    } else if e.contains("Media Source") {
        note("This browser can't play these videos", "Use the latest Safari, Chrome, Edge or Firefox.", false)
    } else if e.contains("cannot play") || e.contains("codec") {
        note("This browser can't play this video", "Try another browser, or save it and open it in a video player.", false)
    } else {
        note("This video didn't play", format!("{}.", cap(&reason(e))), true)
    }
}

#[component]
#[allow(clippy::needless_pass_by_value, reason = "Leptos props are owned")]
pub(super) fn CamView(home: HomeCtx, want: Want, nav: Nav) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let id = RwSignal::new(want.camera.clone());
    let cam = Memo::new(move |_| home.site.with(|s| s.cameras.iter().find(|c| id.with(|id| c.id == *id) && !c.pending).cloned()));
    let name = Memo::new(move |prev: Option<&String>| cam.with(|c| c.as_ref().map(|c| c.name.clone())).or_else(|| prev.cloned()).unwrap_or_default());
    let tz = home.site.with_untracked(|s| s.tz.clone());
    let today = midnight(util::now_ms(), &tz);
    let start = want.day.as_deref().and_then(|d| day_ms(d, &tz)).filter(|&d| d <= today).unwrap_or(today);
    let v = V::new(ctx, home, id, cam, name, DayVideos::follow(ctx, home, start), nav.at);
    v.all.set(want.all);
    v.then.set_value(want.video.clone().map(|id| Then::Video(id, want.play)).or_else(|| (start != today).then_some(Then::Newest)));
    follow(v, nav, want.video.is_none() && start == today);
    follow_page(v, nav);
    view_of(v, nav)
}

impl V {
    fn new(ctx: Ctx, home: HomeCtx, id: RwSignal<String>, cam: Memo<Option<Camera>>, name: Memo<String>, d: DayVideos, at: StoredValue<String>) -> Self {
        Self {
            ctx,
            home,
            site: StoredValue::new(home.site.with_untracked(|s| s.id.clone())),
            id,
            all: RwSignal::new(false),
            cam,
            name,
            d,
            at,
            mode: RwSignal::new(Mode::Idle),
            frame: RwSignal::new(false),
            slow: RwSignal::new(false),
            ended: RwSignal::new(false),
            note: RwSignal::new(None),
            len: RwSignal::new(None),
            poster: RwSignal::new(None),
            resume: StoredValue::new(false),
            sum: RwSignal::new(None),
            confirm: Layer::new().on_close(|| focus_soon("#cv-del")),
            jobs: RwSignal::new(HashMap::new()),
            files: StoredValue::new_local(HashMap::new()),
            sum_video: StoredValue::new(None),
            video: NodeRef::new(),
            stage: NodeRef::new(),
            player: StoredValue::new_local(None),
            epoch: StoredValue::new(0),
            sum_of: StoredValue::new(None),
            here: StoredValue::new_local(HashMap::new()),
            then: StoredValue::new(None),
        }
    }
}

/// The view's parts: the header, the stage with its two lines, the day; and the settings screen in
/// front when open.
fn view_of(v: V, nav: Nav) -> impl IntoView {
    let (ctx, home, cam, name) = (v.ctx, v.home, v.cam, v.name);
    let several = Signal::derive(move || if ctx.sites.with(|s| s.len() > 1) { home.site.with(|s| s.name.clone()) } else { String::new() });
    let listed = Signal::derive(move || v.listed());
    let playing = Signal::derive(move || v.video_on().map(|p| (p.camera, p.id)));
    let open = Callback::new(move |x: Vid| {
        v.then.set_value(None);
        v.show_video(x, true);
        util::window().scroll_to_with_x_and_y(0.0, 0.0);
    });
    let head = move || {
        let n = v.d.all.with(|a| a.iter().filter(|x| listed.with(|c| c.as_ref().is_none_or(|c| *c == x.p.camera))).count());
        let day = move || super::parts::day_title(v.d.day.get(), &v.tz(), ctx.now.get());
        view! { <div class="sec-head"><h2>{day}</h2><span class="hint">{(v.d.state.get() == Load::Ready && n > 0).then(|| super::day::videos(n))}</span></div> }
    };
    view! {
        <section class="camview" style:display=move || if nav.settings.get() { "none" } else { "" }>
            <Header back=(nav.label, nav.back) title=name id="cam-title" under=several>
                <Show when=move || ctx.owner.get() && cam.with(Option::is_some)>
                    <button class="bare gear" id="cv-settings" aria-label=move || format!("{} settings", name.get()) title="Settings" on:click=move |_| nav.open_settings.run(())>{icon::settings()}</button>
                </Show>
            </Header>
            <div class="two">
                <div class="now">
                    <div class="stagebox">
                        {stage(v)}
                        {line_one(v)}
                    </div>
                    {line_two(v)}
                    {own_film(v)}
                </div>
                <div class="then">
                    <div class="daybox">
                        <DayStrip d=v.d go=Callback::new(move |to| v.set_day(to)) />
                        <Chips d=v.d cam=listed pick=Callback::new(move |c| v.choose(c)) />
                        {head}
                        <Hours d=v.d cam=listed />
                    </div>
                    <Videos d=v.d cam=listed playing=playing open=open all=Callback::new(move |()| v.choose(None)) />
                </div>
            </div>
        </section>
        <Show when=move || nav.settings.get() && ctx.owner.get()>
            <CamSettings home=home cam=cam name=name back=nav.close_settings gone=nav.gone />
        </Show>
    }
}

/// What the view follows while open: the camera, the connection, the day's list, and the settings
/// screen in front of it. `live`: it was opened to watch live.
fn follow(v: V, nav: Nav, live: bool) {
    let ctx = v.ctx;
    // the list, for what waits for it
    Effect::new(move |_| v.list_came());
    // a finished day's own film
    Effect::new(move |_| {
        ctx.connects.track();
        if v.d.is_today() || v.all.get() {
            v.sum.set(None);
            v.sum_of.set_value(None);
        } else {
            v.read_summary();
        }
    });
    // live on open, when it can: the page may be opening, with what it saw last time
    Effect::new(move |done: Option<bool>| {
        if done == Some(true) || v.video.get().is_none() {
            return done.unwrap_or(false);
        }
        if done.is_none() {
            focus_soon("#cam-title");
        }
        if !live {
            return true;
        }
        if !ctx.fresh.get() {
            return false;
        }
        if untrack(|| v.mode.get() != Mode::Idle) {
            // a video was picked meanwhile
        } else if v.can_live(true) {
            v.start_live();
        } else if save_data() && v.can_live(false) {
            v.note.set(Some(note("Pick a video below, or watch live", "Live doesn't start by itself while your browser saves data.", false)));
        }
        true
    });
    // the connection: back, what paused resumes
    Effect::new(move |prev: Option<bool>| {
        let on = ctx.connected.get();
        untrack(|| {
            if on && prev == Some(false) {
                let lost = v.note.with(|n| n.as_ref().is_some_and(|n| n.title == NOT_CONNECTED));
                match v.mode.get() {
                    Mode::Past(p) if lost => v.play(p, true),
                    _ if lost => v.note.set(None),
                    _ => {}
                }
                if v.resume.get_value() && !nav.settings.get() && v.can_live(false) {
                    v.resume.set_value(false);
                    v.start_live();
                }
            }
        });
        on
    });
    // the camera goes offline, comes back, or is removed while it's looked at
    Effect::new(move |prev: Option<(String, Option<bool>)>| {
        let id = v.id.get();
        let on = v.cam.with(|c| c.as_ref().map(|c| c.online));
        // kept from last time, it says nothing about now
        if !ctx.fresh.get() {
            return prev.unwrap_or((id, on));
        }
        let was = prev.filter(|p| p.0 == id).and_then(|p| p.1);
        untrack(|| {
            let idle = v.mode.get() == Mode::Idle && v.d.is_today();
            match (was, on) {
                (_, None) => v.stop_live(false),
                (Some(false), Some(true)) if idle && v.can_live(true) => {
                    ctx.frame.say(format!("{} is back.", v.name.get()), false);
                    v.start_live();
                }
                (Some(true), Some(false)) => {
                    ctx.frame.say(format!("{} went offline.", v.name.get()), false);
                    if idle {
                        v.note.set(None);
                    }
                }
                _ => {}
            }
        });
        (id, on)
    });
    // the owner's controls go: an open question closes
    Effect::new(move |_| {
        if !ctx.owner.get() && v.confirm.is_open_now() {
            v.confirm.close();
        }
    });
    // the settings screen: live pauses under it, and resumes after
    Effect::new(move |prev: Option<bool>| {
        let open = nav.settings.get();
        untrack(|| {
            if open && v.mode.get() == Mode::Live {
                v.stop_live(false);
                v.resume.set_value(true);
            } else if !open && prev == Some(true) {
                focus_soon("#cv-settings");
                if v.resume.get_value() && v.can_live(false) {
                    v.resume.set_value(false);
                    v.start_live();
                }
            }
        });
        open
    });
}

/// What the view follows of the page: its title, the tab hidden and shown, the keyboard, leaving.
fn follow_page(v: V, nav: Nav) {
    Effect::new(move |_| {
        let t = if nav.settings.get() { format!("{} settings · Old Phone Home Cam", v.name.get()) } else { format!("{} · Old Phone Home Cam", v.name.get()) };
        doc().set_title(&t);
    });
    // the page hidden (phone locked, another tab): live stops, and comes back with it
    let seen = window_event_listener_untyped("visibilitychange", move |_| {
        if visible() {
            if v.resume.get_value() && !nav.settings.get_untracked() && v.can_live(false) {
                v.resume.set_value(false);
                v.start_live();
            }
        } else if v.mode.get_untracked() == Mode::Live {
            v.stop_live(false);
            v.resume.set_value(true);
        }
    });
    // closing the tab: tell the camera now, not when the connection times out
    let hide = window_event_listener(leptos::ev::pagehide, move |_| v.stop_live(false));
    let keys = window_event_listener(leptos::ev::keydown, move |e| {
        if e.default_prevented() || e.ctrl_key() || e.alt_key() || e.meta_key() || nav.settings.get_untracked() || v.confirm.is_open_now() {
            return;
        }
        // a control with a use of its own for the key keeps it
        let on = e.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok());
        let own = |sel: &str| on.as_ref().is_some_and(|e| e.closest(sel).ok().flatten().is_some());
        if own("input, select, textarea, dialog, [role=slider], .vc") || (e.key() == " " && own("button, a")) || (!e.shift_key() && e.key().starts_with("Arrow") && own(".days")) {
            return;
        }
        // as Back; in full screen the browser keeps Escape for leaving it
        if e.key() == "Escape" {
            if doc().fullscreen_element().is_none() {
                e.prevent_default();
                nav.back.run(());
            }
            return;
        }
        let Some(video) = v.video.get_untracked() else { return };
        let past = matches!(v.mode.get_untracked(), Mode::Past(_) | Mode::Summary(_));
        match (e.key().as_str(), e.shift_key()) {
            ("ArrowLeft", true) => v.step(false),
            ("ArrowRight", true) => v.step(true),
            ("ArrowLeft", false) if past => video.set_current_time((video.current_time() - 10.0).max(0.0)),
            ("ArrowRight", false) if past => video.set_current_time(video.current_time() + 10.0),
            (" ", _) => match v.mode.get_untracked() {
                Mode::Still(p) => v.play(p, false),
                _ if past && video.paused() => util::play(&video),
                _ if past => {
                    let _ = video.pause();
                }
                _ => return,
            },
            ("f" | "F", _) => {
                if let Some(s) = v.stage.get_untracked() {
                    fill_screen(&s, &video);
                }
            }
            _ => return,
        }
        e.prevent_default();
    });
    on_cleanup(move || {
        for h in [seen, hide, keys] {
            h.remove();
        }
        v.stop_live(false);
        if let Some(u) = v.sum_video.try_get_value().flatten() {
            let _ = web_sys::Url::revoke_object_url(&u);
        }
    });
}

/// The stage: the video, or a picture, with what it is on it.
fn stage(v: V) -> impl IntoView {
    let msg = Memo::new(move |_| v.message());
    let is_past = move || v.mode.with(|m| matches!(m, Mode::Past(_) | Mode::Summary(_)));
    let of_a_day = move || v.mode.with(|m| matches!(m, Mode::Still(_) | Mode::Past(_) | Mode::Summary(_)));
    let poster = move || if of_a_day() { v.poster.get() } else { v.ctx.pics.latest.with(|m| m.get(&v.id.get()).map(|p| p.0.clone())) };
    let dim = move || msg.with(|m| m.as_ref().is_some_and(|m| m.1));
    let off = move || msg.with(Option::is_some) && v.mode.with(|m| *m == Mode::Idle);
    let live = Memo::new(move |_| v.mode.with(|m| *m == Mode::Live) && v.frame.get() && msg.with(Option::is_none));
    let playing = move |_| {
        if v.frame.get_untracked() {
            return;
        }
        v.frame.set(true);
        match v.mode.get_untracked() {
            Mode::Live => v.ctx.frame.say(format!("Live from {}.", v.name.get_untracked()), false),
            Mode::Past(p) => v.ctx.frame.say(format!("Playing {}, {}.", hm(p.start, &v.tz()), v.name.get_untracked()), false),
            _ => {}
        }
    };
    let ended = move |_| v.ended.set(v.mode.with_untracked(|m| matches!(m, Mode::Past(_))));
    let full = move |_| {
        if let (Some(s), Some(x)) = (v.stage.get_untracked(), v.video.get_untracked()) {
            fill_screen(&s, &x);
        }
    };
    // over the live picture: "Stop watching", for a while after a touch
    let shown = RwSignal::new(false);
    let touch = StoredValue::new(0u32);
    let show = move |_| {
        if !live.get_untracked() {
            return;
        }
        shown.update(|s| *s = !*s);
        touch.update_value(|t| *t += 1);
        let mine = touch.get_value();
        spawn_local(async move {
            util::sleep(8_000).await;
            if touch.try_get_value() == Some(mine) {
                shown.try_set(false);
            }
        });
    };
    view! {
        <div class="stage" class:off=off node_ref=v.stage>
            <video node_ref=v.video playsinline muted on:playing=playing on:ended=ended on:seeking=move |_| v.ended.set(false)></video>
            {move || (!v.frame.get()).then(|| poster().map(|u| view! { <img class="poster" src=u alt="" /> }))}
            <div class="dim" class:on=dim></div>
            <Show when=move || is_past() && v.frame.get()>
                <PlayBar video=v.video whole=v.stage len=Signal::derive(move || v.len.get().map(|s| s as f64)) quiet=Signal::derive(move || msg.with(Option::is_some)) />
            </Show>
            {move || v.mode.with(|m| if let Mode::Still(p) = m { Some(p.clone()) } else { None }).map(|p| view! {
                <button class="bare bigplay" aria-label="Play" on:click=move |_| v.play(p.clone(), false)>{icon::play()}</button>
            })}
            {move || msg.get().map(|(n, _)| view! {
                <div class="msg">
                    <p class="t">{off().then(icon::offline)}<span>{n.title}</span></p>
                    {(!n.line.is_empty()).then(|| view! { <p>{n.line}</p> })}
                    {n.retry.then(|| view! { <button class="onpic" on:click=move |_| v.retry()>"Try again"</button> })}
                </div>
            })}
            <Show when=move || live.get()>
                <div class="livebar" class:on=shown on:click=show>
                    <button class="onpic stopwatch" on:click=move |_| v.stop_live(true)>"Stop watching"</button>
                    <button class="bare fs" aria-label="Full screen" title="Full screen" on:click=full>{icon::full_screen()}</button>
                </div>
            </Show>
        </div>
    }
}

/// Under the picture, and staying with it: what it shows, and the videos before and after.
fn line_one(v: V) -> impl IntoView {
    let shows = Memo::new(move |_| v.shows());
    let live = move || v.mode.with(|m| *m == Mode::Live) && v.frame.get();
    let on = Memo::new(move |_| v.video_on());
    let beside = move |later: bool| Memo::new(move |_| on.with(|p| p.as_ref().is_some_and(|p| v.d.beside(p, v.listed().as_deref(), later).is_some())));
    let (earlier, later) = (beside(false), beside(true));
    let any = move || shows.with(|s| !s.0.is_empty() || !s.1.is_empty());
    view! {
        <Show when=any>
            <div class="line1">
                <p class="what" class:live=live><b>{move || shows.get().0}</b>{move || shows.get().1}</p>
                <Show when=move || on.with(Option::is_some)>
                    <div class="step">
                        <button class="quiet" disabled=move || !earlier.get() on:click=move |_| v.step(false)>{icon::back()}"Earlier"</button>
                        <button class="quiet" disabled=move || !later.get() on:click=move |_| v.step(true)>"Later"{icon::next()}</button>
                    </div>
                </Show>
            </div>
        </Show>
    }
}

/// What can be done to it: talk while live; save, share or delete a video; and the way to live.
fn line_two(v: V) -> impl IntoView {
    let ctx = v.ctx;
    let talks = Memo::new(move |_| ctx.owner.get() && !util::in_app() && v.cam.with(|c| c.as_ref().is_some_and(|c| c.talks && !v.home.cam_fixed_from_here(ctx, &c.id))));
    let is_live = Memo::new(move |_| v.mode.with(|m| *m == Mode::Live));
    let can_go_live = Memo::new(move |_| !is_live.get() && v.blocked().is_none());
    let on = Memo::new(move |_| v.video_on());
    let row = move || {
        if let Some(p) = on.get() {
            return Some(actions(v, p).into_any());
        }
        if let Mode::Summary(_) = v.mode.get() {
            return v.sum.get().map(|s| film_actions(v, s).into_any());
        }
        (is_live.get() && talks.get()).then(|| view! { <Talk site=v.site() id=v.id.get() name=v.name /> }.into_any())
    };
    view! {
        <div class="line2">
            {row}
            <Show when=move || can_go_live.get() && !v.confirm.is_open()><button class="golive" on:click=move |_| v.go_live()>"Watch live"</button></Show>
        </div>
    }
}

/// A job's message: progress, done, or what went wrong.
fn job_line(job: Memo<Job>) -> impl IntoView {
    move || job.with(|j| (!j.line.is_empty()).then(|| view! { <p class=format!("jobmsg {}", j.tone) role="status">{j.line.clone()}</p> }))
}

/// Save, Share and Delete (the owner) of the video on the stage, or Delete's question.
fn actions(v: V, p: Period) -> impl IntoView {
    let ctx = v.ctx;
    let job = {
        let id = p.id.clone();
        Memo::new(move |_| v.jobs.with(|j| j.get(&id).cloned().unwrap_or_default()))
    };
    let off = move || !ctx.connected.get() || v.cam.with(Option::is_none);
    let busy = Signal::derive(move || job.with(|j| !j.busy.is_empty()));
    let time = hm(p.start, &v.tz());
    let label = |what: &str| format!("{what} the {time} video");
    let (sl, shl, dl) = (label("Save"), label("Share"), label("Delete"));
    let error = Signal::derive(move || job.with(|j| if j.tone == "err" { j.line.clone() } else { String::new() }));
    move || {
        let (p, sl, shl, dl) = (p.clone(), sl.clone(), shl.clone(), dl.clone());
        if v.confirm.is_open() && ctx.owner.get() {
            return view! {
                <Ask question="Delete this video everywhere? It can't be undone." keep="Keep it" act="Delete" acting="Deleting…" busy=busy error=error off=Signal::derive(off)
                    on_keep=Callback::new(move |()| v.confirm.close()) on_act=Callback::new(move |()| v.delete(p.clone())) />
            }
            .into_any();
        }
        let keep = if p.open {
            // one with no end yet can't be saved
            let q = p;
            view! { <p class="hint">{move || if recording(v.d, &q) { "You can save it when it's done recording." } else { "The end is missing, so it can't be saved." }}</p> }.into_any()
        } else {
            let (p2, p3) = (p.clone(), p.clone());
            let share = can_share().then(|| {
                let title = format!("{} {} {}", v.name.get_untracked(), day_label(p.start, &v.tz(), util::now_ms(), false), hm(p.start, &v.tz()));
                let ready = move || job.with(|j| j.ready);
                view! {
                    <button class=move || if ready() { "share" } else { "secondary share" } disabled=move || off() || busy.get() aria-busy=move || busy.get().to_string() aria-label=shl
                        on:click=move |_| {
                            let (p, file) = (p3.clone(), util::file_name(&v.name.get_untracked(), &stamp(p3.start, &v.tz(), true), "mp4"));
                            v.share(p.id.clone(), title.clone(), async move || Ok(util::file(&v.video_bytes(&p).await?, &file, "video/mp4").into_iter().collect()));
                        }>
                        {icon::share()}{move || if job.with(|j| j.busy == "Preparing…") { "Preparing…" } else if ready() { "Share now" } else { "Share" }}
                    </button>
                }
            });
            view! {
                <button class="secondary" disabled=move || off() || busy.get() aria-busy=move || busy.get().to_string() aria-label=sl on:click=move |_| v.save(p2.clone())>
                    {icon::save()}{move || if job.with(|j| j.busy == "Saving…") { "Saving…" } else { "Save" }}
                </button>
                {share}
            }
            .into_any()
        };
        view! {
            {keep}
            <Show when=move || ctx.owner.get()>
                <button class="quiet del" id="cv-del" disabled=off aria-label=dl.clone() on:click=move |_| v.confirm.open()>"Delete"</button>
            </Show>
            {job_line(job)}
        }
        .into_any()
    }
}

/// This browser can hand a video file to the share sheet.
fn can_share() -> bool {
    thread_local! { static CAN: bool = util::file(&[], "v.mp4", "video/mp4").is_some_and(|f| util::can_share(&[f])) }
    CAN.with(|c| *c)
}

/// The camera's own film of a finished day, where its home computer made one: a line that plays it.
fn own_film(v: V) -> impl IntoView {
    move || {
        let s = v.sum.get().filter(|_| v.mode.with(|m| !matches!(m, Mode::Summary(_))))?;
        let words = if s.video.is_some() { "The day in 10 seconds" } else { "The day in one picture" };
        Some(view! {
            <button type="button" class="bare recapline" on:click=move |_| v.play_summary()>
                <span class="pic">{s.url.map(|u| view! { <img src=u alt="" /> })}{s.video.is_some().then(|| view! { <span class="go">{icon::play()}</span> })}</span>
                <span class="t">{format!("{}: {}", v.name.get(), words.to_lowercase())}</span>
                <span class="go">{icon::next()}</span>
            </button>
        })
    }
}

/// Save and share that film.
fn film_actions(v: V, s: Sum) -> impl IntoView {
    let job = Memo::new(move |_| v.jobs.with(|j| j.get("summary").cloned().unwrap_or_default()));
    let has_video = s.video.is_some();
    let (name, tz) = (v.name.get_untracked(), v.tz());
    let file = move |ext| recap_file(&name, s.day, &tz, ext);
    let (pic, vid) = (file("jpg"), file("mp4"));
    let url = s.url.clone().unwrap_or_default();
    let save = move |_| {
        if !has_video {
            util::save(&url, &pic);
            return v.done("summary", "Look in your downloads.", "The picture is in your downloads.".into());
        }
        let vid = vid.clone();
        spawn_local(async move {
            match v.summary_url().await {
                Ok(u) => {
                    util::save(&u, &vid);
                    v.done("summary", "Look in your downloads.", "The film is in your downloads.".into());
                }
                Err(e) => v.failed("summary", "save", &e),
            }
        });
    };
    let share = move |_| {
        let (pic_name, vid_name, s) = (file("jpg"), file("mp4"), s.clone());
        let title = format!("{} {}", v.name.get_untracked(), day_label(s.day, &v.tz(), util::now_ms(), false));
        v.share("summary".into(), title, async move || {
            let c = v.client().ok_or("disconnected")?;
            Ok(match (s.video, s.pic) {
                (Some(h), _) => util::file(&v.summary_bytes(&h, s.day).await?, &vid_name, "video/mp4"),
                (None, Some(h)) => util::file(&c.fetch(&h).await?, &pic_name, "image/jpeg"),
                _ => None,
            }
            .into_iter()
            .collect())
        });
    };
    let busy = move || job.with(|j| !j.busy.is_empty());
    let ready = move || job.with(|j| j.ready);
    view! {
        <button class="secondary" disabled=busy on:click=save>{icon::save()}"Save"</button>
        {can_share().then(|| view! {
            <button class=move || if ready() { "share" } else { "secondary share" } disabled=busy on:click=share>{icon::share()}{move || if busy() { "Preparing…" } else if ready() { "Share now" } else { "Share" }}</button>
        })}
        {job_line(job)}
    }
}
