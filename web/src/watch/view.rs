//! A camera's view (docs/design/02-camview.md): the stage (live video, or a video of the day) with
//! the line under it, the day and its hours, and the day's videos by hour, with what can be done
//! to the one playing. Its settings are a screen of their own (settings.rs).

#![allow(clippy::large_types_passed_by_value, reason = "V is a Copy handle of signals, moved into each closure")]

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use leptos::prelude::*;
use leptos::task::spawn_local;
use proto::{Action, Camera, Kind, Ms, Period, Piece, Query, days_from_civil};
use wasm_bindgen::{JsCast, JsValue};

use super::cam::cam_state;
use super::playbar::{PlayBar, fill_screen};
use super::recap::and;
use super::settings::{CamSettings, Gone};
use super::talk::Talk;
use super::time::{DAY, clock, day_label, hm, hms, hour_label, hour_short, length, midnight, recap_file, stamp};
use super::{Ctx, HomeCtx, blob_url, calm, focus, focus_soon, mq, notice, reason, replace_url, saved, visible};
use crate::cache;
use crate::client::Client;
use crate::player::{FULL, Player, mime_of};
use crate::util::{self, Res};

/// A live segment waiting for the player: (is the init segment, its bytes).
type Segment = (bool, Vec<u8>);

/// Rows shown per hour until "Show more".
const CAP: usize = 20;

/// What the stage shows.
#[derive(Clone, PartialEq, Debug)]
enum Mode {
    Idle,
    Live,
    Past(Period),
    /// the day recap of the day starting then
    Summary(Ms),
}

/// A message on the picture: title, line, whether "Try again" helps, and what the now bar says
/// meanwhile (empty: its usual words).
#[derive(Clone, PartialEq, Eq, Debug)]
struct Note {
    title: String,
    line: String,
    retry: bool,
    now: String,
}

fn note(title: impl Into<String>, line: impl Into<String>, retry: bool, now: impl Into<String>) -> Note {
    Note { title: title.into(), line: line.into(), retry, now: now.into() }
}

/// The day's list, as read.
#[derive(Clone, PartialEq, Eq, Debug)]
enum Load {
    Loading,
    Failed(String),
    Lost,
    Ready,
}

/// A video in the list: its period, its hour, its time ("15:02"; "15:02:10" when two share a
/// minute).
#[derive(Clone, PartialEq, Debug)]
struct Row {
    p: Period,
    hour: usize,
    time: String,
}

/// A row's job: its busy label, its message line (tone "ok", "err", or "" while working), and
/// whether a file waits for "Share now".
#[derive(Clone, PartialEq, Eq, Debug, Default)]
struct Job {
    busy: &'static str,
    line: String,
    tone: &'static str,
    ready: bool,
}

/// The day recap: its day, picture (hash, and object URL once loaded) and video (hash).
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
    /// "‹ Cameras"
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
    id: StoredValue<String>,
    /// none once it was removed
    cam: Memo<Option<Camera>>,
    /// its name (the last one known)
    name: Memo<String>,
    day: RwSignal<Ms>,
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
    load: RwSignal<Load>,
    rows: RwSignal<Vec<Row>>,
    /// hours shown in full
    more: RwSignal<Vec<usize>>,
    sum: RwSignal<Option<Sum>>,
    /// the playing row's Delete asks
    confirm: RwSignal<bool>,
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
    /// a newer list read drops an older one
    lgen: StoredValue<u32>,
    /// the day whose recap was asked for
    sum_day: StoredValue<Option<Ms>>,
    fails: RwSignal<u8>,
    read_at: RwSignal<Ms>,
    list_slow: RwSignal<bool>,
    /// the hour at the top of the list
    in_view: RwSignal<Option<usize>>,
    /// how far down the sticky parts reach, px
    stick: StoredValue<f64>,
    /// a video to play once the day's list is read (a day recap's moment)
    want: StoredValue<Option<String>>,
}

thread_local! {
    /// The video the next camera view opened plays: (camera, period).
    static WANT: RefCell<Option<(String, String)>> = const { RefCell::new(None) };
}

/// Open a camera's view playing one of its videos: set before the address changes to it.
pub(super) fn want_video(camera: &str, period: &str) {
    WANT.with(|w| *w.borrow_mut() = Some((camera.into(), period.into())));
}

/// The browser asks to save data.
fn save_data() -> bool {
    util::get(&util::get(&util::window().navigator(), "connection"), "saveData").as_bool() == Some(true)
}

/// "Sentence" from "sentence".
fn cap(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or_default(|f| f.to_uppercase().chain(c).collect())
}

fn videos(n: usize) -> String {
    match n {
        0 => "No videos".into(),
        1 => "1 video".into(),
        n => format!("{n} videos"),
    }
}

fn doc() -> web_sys::Document {
    util::window().document().expect("a document")
}

/// The day's periods with video, newest first, as rows.
fn rows_of(mut v: Vec<Period>, tz: &str) -> Vec<Row> {
    // movement only (light changes and false starts keep no video)
    v.retain(|p| p.open || p.is_movement());
    v.sort_by_key(|p| std::cmp::Reverse(p.start));
    let c: Vec<[i64; 6]> = v.iter().map(|p| clock(p.start, tz)).collect();
    let same = |i: usize, j: usize| c.get(j).is_some_and(|x| x[3..5] == c[i][3..5]);
    v.into_iter()
        .enumerate()
        .map(|(i, p)| {
            let k = c[i];
            let time = if same(i, i + 1) || (i > 0 && same(i, i - 1)) { hms(p.start, tz) } else { hm(p.start, tz) };
            Row { p, hour: k[3].clamp(0, 23) as usize, time }
        })
        .collect()
}

/// The 16:9 middle of a period's picture, as fractions of its width and height.
pub(super) fn middle(p: &Period) -> (f32, f32) {
    let wide = 16.0 / 9.0;
    let a = if p.width > 0 && p.height > 0 { p.width as f32 / p.height as f32 } else { wide };
    if a > wide { (wide / a, 1.0) } else { (1.0, a / wide) }
}

/// The movement boxes as percentages (left, top, width, height) of a 16:9 picture cut from the
/// period's own picture size (`object-fit: cover`).
fn boxes(p: &Period) -> Vec<[f32; 4]> {
    let (fx, fy) = middle(p);
    let at = |v: f32, f: f32| ((v - (1.0 - f) / 2.0) / f).clamp(0.0, 1.0) * 100.0;
    p.boxes.iter().map(|b| [at(b[0], fx), at(b[1], fy), at(b[2], fx) - at(b[0], fx), at(b[3], fy) - at(b[1], fy)]).filter(|b| b[2] > 0.5 && b[3] > 0.5).collect()
}

/// A day from the address (`2026-12-12`), as days since 1970.
fn parse_day(s: &str) -> Option<i64> {
    let mut it = s.split('-').map(|x| x.parse::<i64>().ok());
    let (y, m, d) = (it.next()??, it.next()??, it.next()??);
    ((1..=12).contains(&m) && (1..=31).contains(&d)).then(|| days_from_civil(y, m, d))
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

    /// An open video is still recording only while its camera is online and it is the newest
    /// video: a camera records one at a time, so an older open one was cut short.
    fn recording(self, p: &Period) -> bool {
        p.open && self.cam.with(|c| c.as_ref().is_some_and(|c| c.online)) && self.rows.with(|r| r.first().is_none_or(|r| r.p.id == p.id))
    }

    fn client(self) -> Option<Rc<Client>> {
        self.ctx.client.get_untracked()
    }

    /// The view is still there: async work checks this after a wait, as the view may have closed.
    fn alive(self) -> bool {
        self.epoch.try_get_value().is_some()
    }

    fn today(self) -> Ms {
        midnight(self.ctx.now.get().max(util::now_ms()), &self.tz())
    }

    /// When live can't be watched now: the picture's message, the now bar's words in it.
    fn blocked(self) -> Option<Note> {
        let name = self.name.get();
        let Some((online, retired, seen)) = self.cam.with(|c| c.as_ref().map(|c| (c.online, c.settings.retired, c.seen))) else {
            return Some(note(format!("{name} was removed"), "", false, "Not playing"));
        };
        if self.ctx.starting.get() {
            Some(note("Connecting…", "", false, "Connecting…"))
        } else if !self.ctx.connected.get() {
            Some(note("Not connected", "You can watch when the connection is back.", false, "Not connected"))
        } else if self.home.offline() {
            Some(note("The home is offline", "Live video waits until it's back. Videos kept on the server still play.", false, "The home is offline"))
        } else if online {
            None
        } else if retired {
            Some(note(format!("{name} is retired"), "Its videos below still play.", false, format!("{name} is offline")))
        } else {
            let seen = if seen > 0 { format!("Seen {}. ", self.ctx.ago(seen, &self.tz())) } else { String::new() };
            Some(note(format!("{name} is offline"), format!("{seen}Its videos below still play."), false, format!("{name} is offline")))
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
            Mode::Idle => Some((self.blocked().unwrap_or_else(|| note("Pick a video below, or watch live.", "", false, "")), true)),
            Mode::Live => (!frame && slow).then(|| (note(format!("Connecting to {}…", self.name.get()), "", false, ""), true)),
            Mode::Past(_) if !frame => slow.then(|| (note("Loading the video…", "", false, ""), true)),
            Mode::Past(_) | Mode::Summary(_) => None,
        }
    }

    /// The now bar: (its strong part, the rest).
    fn now_bar(self) -> (String, String) {
        let (tz, now) = (self.tz(), self.ctx.now.get());
        match self.mode.get() {
            Mode::Live if self.frame.get() => ("Live now".into(), String::new()),
            Mode::Live => (String::new(), "Connecting…".into()),
            Mode::Past(p) => {
                let rest = if self.recording(&p) {
                    " · still recording".into()
                } else if p.open {
                    " · cut short".into()
                } else {
                    self.len.get().map_or_default(|s| format!(" · {} video", length(s, false)))
                };
                (format!("{}, {}", day_label(p.start, &tz, now, false), hm(p.start, &tz)), rest)
            }
            Mode::Summary(d) => {
                let what = if self.sum.with(|s| s.as_ref().is_some_and(|s| s.video.is_some())) { " · Day recap" } else { " · Picture of the day" };
                (day_label(d, &tz, now, false), what.into())
            }
            Mode::Idle => {
                let n = self.note.get().filter(|n| !n.now.is_empty()).or_else(|| self.blocked());
                (String::new(), n.map_or_else(|| "Not playing".into(), |n| n.now))
            }
        }
    }

    /// The stage starts on something new: what it did stops. The new request's number.
    fn reset(self, mode: Mode) -> u32 {
        self.epoch.update_value(|e| *e += 1);
        // something new on the stage: live paused earlier no longer comes back over it
        self.resume.set_value(false);
        self.player.set_value(None);
        self.confirm.set(false);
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
        if let (Some(c), Some(id)) = (self.ctx.client.try_get_untracked().flatten(), self.id.try_get_value()) {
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
            &self.id.get_value(),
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
            while self.epoch.try_get_value() == Some(mine) {
                // a frozen picture must not pass for a quiet room
                let quiet = util::mono() - last.get();
                let why = if c.closed.get() {
                    Some(note("Live stopped", "The connection was lost. Live starts again when it's back.", false, "Not connected"))
                } else if opened && quiet > 8.0 {
                    Some(note("Live stopped", format!("No video from {name} for 8 seconds."), true, "Live stopped"))
                } else if !opened && quiet > 20.0 {
                    Some(note(format!("{name} didn't start live video"), "Its connection may be weak. Try again in a moment.", true, "Live didn't start"))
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

    fn toggle(self) {
        if self.mode.get_untracked() == Mode::Live {
            self.stop_live(true);
        } else {
            self.start_live();
        }
    }

    /// "Try again": the video again, else live.
    fn retry(self) {
        match self.mode.get_untracked() {
            Mode::Past(p) => self.play(p, true),
            _ => self.start_live(),
        }
    }

    /// A period's pieces, in order.
    async fn pieces(self, c: &Client, period: &str) -> Res<Vec<Piece>> {
        let camera = self.id.try_get_value().ok_or("disconnected")?;
        let mut v: Vec<Piece> = c.query(Query::PeriodPieces { site: self.site(), camera, period: period.into() }).await?;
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
        let pic = p.picture.clone();
        spawn_local(async move {
            if let (Some(c), Some(h)) = (self.ctx.client_soon().await, pic) {
                let u = self.ctx.pics.url(&c, &h).await;
                if self.epoch.try_get_value() == Some(mine) {
                    self.poster.try_set(u);
                }
            }
        });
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
        let pieces = self.pieces(&c, &p.id).await?;
        let (init, chunks) = pieces.split_first().ok_or("this period has no video")?;
        let init = c.fetch(&init.hash).await?;
        let mime = mime_of(&init).or_else(|| p.codec.as_ref().map(|c| format!("video/mp4; codecs=\"{c}\""))).ok_or("unknown codec")?;
        let current = move || self.epoch.try_get_value() == Some(mine);
        let first = c.fetch(&chunks.first().ok_or("this period has no video")?.hash).await?;
        if !current() {
            return Ok(());
        }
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

    /// Read the day's list: afresh (`full`: a skeleton first), or merged into what shows.
    fn read(self, full: bool) {
        let full = full || self.load.get_untracked() != Load::Ready;
        let (d, tz) = (self.day.get_untracked(), self.tz());
        let key = cache::videos(&self.site(), &self.id.get_value(), d);
        if full {
            self.more.set(vec![]);
            self.confirm.set(false);
        }
        // seen before: that list at once, and the new one merged into it
        let kept = if full { cache::get::<Vec<Period>>(&key) } else { None };
        let full = full && kept.is_none();
        if let Some((at, p)) = kept {
            self.rows.set(rows_of(p, &tz));
            self.load.set(Load::Ready);
            self.read_at.set(at);
        } else if full {
            self.rows.set(vec![]);
        }
        let Some(c) = self.client() else {
            if full {
                self.load.set(if self.ctx.starting.get_untracked() { Load::Loading } else { Load::Lost });
            }
            return;
        };
        self.play_wanted();
        if self.sum_day.get_value() != Some(d) {
            self.sum_day.set_value(Some(d));
            self.read_summary(c.clone(), d);
        }
        self.lgen.update_value(|g| *g += 1);
        let mine = self.lgen.get_value();
        if full {
            self.load.set(Load::Loading);
            self.list_slow.set(false);
            spawn_local(async move {
                util::sleep(1000).await;
                if self.lgen.try_get_value() == Some(mine) {
                    self.list_slow.try_set(true);
                }
            });
        }
        let q = Query::Periods { site: self.site(), camera: self.id.get_value(), from: d, to: d + DAY };
        spawn_local(async move {
            let r = c.query::<Vec<Period>>(q).await;
            if self.lgen.try_get_value() != Some(mine) {
                return;
            }
            match r {
                Ok(p) => {
                    cache::put(&key, &p);
                    let rows = rows_of(p, &tz);
                    // a deleted video leaves the stage
                    if let Mode::Past(p) = self.mode.get_untracked()
                        && p.start >= d
                        && p.start < d + DAY
                        && !rows.iter().any(|r| r.p.id == p.id)
                    {
                        self.halt();
                        self.mode.set(Mode::Idle);
                        self.note.set(Some(note("This video was deleted.", "Pick another video, or watch live.", false, "")));
                    }
                    let anchor = if full { None } else { self.anchor() };
                    self.rows.set(rows);
                    self.play_wanted();
                    self.want.set_value(None);
                    self.load.set(Load::Ready);
                    self.fails.set(0);
                    self.read_at.set(util::now_ms());
                    // what the person looks at stays where it is
                    request_animation_frame(move || {
                        if let Some((id, top)) = anchor
                            && let Some(now) = row_top(&id)
                        {
                            util::window().scroll_by_with_x_and_y(0.0, now - top);
                        }
                        self.spot();
                    });
                }
                Err(e) if full => self.load.set(if e == "disconnected" { Load::Lost } else { Load::Failed(self.why(&e)) }),
                Err(_) => self.fails.update(|n| *n += 1),
            }
        });
    }

    /// Play the video the view was opened for, once it's in the list.
    fn play_wanted(self) {
        let Some(id) = self.want.get_value() else { return };
        if let Some(p) = self.rows.with_untracked(|r| r.iter().find(|r| r.p.id == id).map(|r| r.p.clone())) {
            self.want.set_value(None);
            self.play(p, false);
        }
    }

    /// The day recap, if the home has made one.
    fn read_summary(self, c: Rc<Client>, d: Ms) {
        self.sum.set(None);
        if let Some(u) = self.sum_video.get_value() {
            let _ = web_sys::Url::revoke_object_url(&u);
            self.sum_video.set_value(None);
        }
        let q = Query::Recaps { site: self.site(), camera: self.id.get_value(), from: d, to: d + DAY / 2 };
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
            if self.day.try_get_untracked() == Some(d) {
                self.sum.set(Some(Sum { day: d, pic, url, video }));
            }
        });
    }

    /// The first row fully in view under the sticky parts, and where it is.
    fn anchor(self) -> Option<(String, f64)> {
        let st = self.stick.get_value();
        let rows = doc().query_selector_all(".cv-list li.row").ok()?;
        (0..rows.length()).filter_map(|i| rows.item(i)?.dyn_into::<web_sys::Element>().ok()).find_map(|e| {
            let top = e.get_bounding_client_rect().top();
            (top >= st).then(|| (e.get_attribute("data-id").unwrap_or_default(), top))
        })
    }

    /// Mark the hour at the top of the list.
    fn spot(self) {
        let Some(st) = self.stick.try_get_value() else { return };
        let Ok(groups) = doc().query_selector_all(".cv-list section.hour") else { return };
        let mut h = None;
        for e in (0..groups.length()).filter_map(|i| groups.item(i)?.dyn_into::<web_sys::Element>().ok()) {
            if h.is_some() && e.get_bounding_client_rect().top() > st + 1.0 {
                break;
            }
            h = e.get_attribute("data-h").and_then(|h| h.parse().ok());
        }
        if self.in_view.try_get_untracked().is_some_and(|x| x != h) {
            self.in_view.try_set(h);
        }
    }

    /// Scroll the list to hour `h`, or the nearest one with videos (ties: the later); which.
    fn jump(self, h: usize, smooth: bool) -> Option<usize> {
        let to = self.rows.with_untracked(|r| r.iter().map(|r| r.hour).min_by_key(|&x| (x.abs_diff(h), std::cmp::Reverse(x))))?;
        let el = doc().get_element_by_id(&format!("cv-h{to}"))?;
        let o = web_sys::ScrollIntoViewOptions::new();
        o.set_block(web_sys::ScrollLogicalPosition::Start);
        o.set_behavior(if smooth && !calm() { web_sys::ScrollBehavior::Smooth } else { web_sys::ScrollBehavior::Auto });
        el.scroll_into_view_with_scroll_into_view_options(&o);
        Some(to)
    }

    fn set_day(self, d: Ms) {
        let tz = self.tz();
        let today = midnight(util::now_ms(), &tz);
        let d = d.min(today);
        if d == self.day.get_untracked() {
            return;
        }
        self.day.set(d);
        let day = if d == today { String::new() } else { format!("&day={}", stamp(d, &tz, false)) };
        replace_url(&format!("#camera={}{day}", self.id.get_value()));
        // the new day starts in view
        if let Some(list) = doc().query_selector(".cv-list").ok().flatten() {
            let w = util::window();
            let y = w.scroll_y().unwrap_or(0.0);
            let st = if mq("(min-width: 60rem)") { 0.0 } else { self.stick.get_value() };
            let to = list.get_bounding_client_rect().top() + y - st;
            if y > to {
                w.scroll_to_with_x_and_y(0.0, to);
            }
        }
    }

    /// A reply's error, as the end of "Couldn't save: …".
    fn why(self, e: &str) -> String {
        if e.contains("no video") {
            "this video is gone".into()
        } else if e.contains("agent is offline") {
            "it's kept at home, and the home is offline".into()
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
        let pieces = self.pieces(&c, &p.id).await?;
        let mut bytes = vec![];
        for (i, x) in pieces.iter().enumerate() {
            bytes.extend(c.fetch(&x.hash).await?);
            self.job(&p.id, |j| j.line = format!("Getting the video ready: {}%", (i + 1) * 100 / pieces.len()));
        }
        if bytes.is_empty() {
            return Err("this period has no video".into());
        }
        // from 0:00 in any player (recorder clips keep their place in the recording)
        let bytes = media::from_zero(&bytes).unwrap_or(bytes);
        Ok(saved::recording(bytes, p, &self.name.get_untracked(), &self.home_name(), &self.tz()))
    }

    fn save(self, p: Period, time: String) {
        let file = util::file_name(&self.name.get_untracked(), &stamp(p.start, &self.tz(), true), "mp4");
        self.job(&p.id, |j| *j = Job { busy: "Saving…", line: "Getting the video ready: 0%".into(), ..Job::default() });
        spawn_local(async move {
            match self.video_bytes(&p).await.and_then(|b| blob_url(&b, "video/mp4").ok_or_else(|| "cannot make the file".into())) {
                Ok(url) => {
                    util::save(&url, &file);
                    self.done(&p.id, "✓ Saved to your downloads.", format!("The {time} video is saved to your downloads."));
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
            focus_soon(".cv-list .share");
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
                    focus_soon(".cv-list .share");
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

    fn delete(self, p: Period, time: String) {
        let Some(c) = self.client() else { return };
        self.job(&p.id, |j| *j = Job { busy: "Deleting…", ..Job::default() });
        let a = Action::DeletePeriod { site: self.site(), camera: self.id.get_value(), period: p.id.clone() };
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
                    if self.mode.with_untracked(|m| matches!(m, Mode::Past(q) if q.id == p.id)) {
                        self.halt();
                        self.mode.set(Mode::Idle);
                        self.note.set(Some(note("Video deleted.", "Pick another video, or watch live.", false, "")));
                    }
                    self.confirm.set(false);
                    // focus: the row that takes its place (older), else the newer one
                    let mut next = None;
                    self.rows.update(|r| {
                        if let Some(i) = r.iter().position(|r| r.p.id == p.id) {
                            r.remove(i);
                            next = r.get(i).or_else(|| r.get(i.wrapping_sub(1))).map(|r| r.p.id.clone());
                        }
                    });
                    self.ctx.frame.say(format!("Deleted the {time} video."), false);
                    focus_soon(next.map_or_else(|| "#cv-empty".into(), |id| format!("li.row[data-id=\"{id}\"] .rowbtn")));
                }
                Err(e) => {
                    self.failed(&p.id, "delete", &e);
                    focus_soon("#cv-cancel");
                }
            }
        });
    }
}

/// Where a row is on screen.
fn row_top(id: &str) -> Option<f64> {
    Some(doc().query_selector(&format!("li.row[data-id=\"{id}\"]")).ok()??.get_bounding_client_rect().top())
}

/// A past video's problem, on the picture (Playbook §1).
fn past_error(e: &str, name: &str) -> Note {
    let n = |t: &str, l: &str, retry| note(t, l, retry, "");
    if e.contains("no video") {
        n("This video is gone", "It may have been deleted to make room.", false)
    } else if e.contains("agent is offline") {
        n("This video is at home", "The home is offline. It plays again when the home is back.", false)
    } else if e.contains("camera, which is offline") {
        note(format!("This video is on {name}"), format!("{name} is offline. It plays again when it's back."), false, "")
    } else if e.contains("did not arrive") {
        n("Part of this video didn't arrive", "The connection may be slow.", true)
    } else if e == "disconnected" {
        n("Not connected", "The video plays again when the connection is back.", false)
    } else if e.contains("Media Source") {
        n("This browser can't play these videos", "Use the latest Safari, Chrome, Edge or Firefox.", false)
    } else if e.contains("cannot play") || e.contains("codec") {
        n("This browser can't play this video", "Try another browser, or Save video and open it in a video player.", false)
    } else {
        note("Couldn't play this video", format!("{}.", cap(&reason(e))), true, "")
    }
}

#[component]
#[allow(clippy::needless_pass_by_value, reason = "Leptos props are owned")]
pub(super) fn CamView(home: HomeCtx, id: String, day: Option<String>, nav: Nav) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let cam = {
        let id = id.clone();
        Memo::new(move |_| home.site.with(|s| s.cameras.iter().find(|c| c.id == id && !c.pending).cloned()))
    };
    let name = Memo::new(move |prev: Option<&String>| cam.with(|c| c.as_ref().map(|c| c.name.clone())).or_else(|| prev.cloned()).unwrap_or_default());
    let tz = home.site.with_untracked(|s| s.tz.clone());
    let today = midnight(util::now_ms(), &tz);
    let start = day.as_deref().and_then(parse_day).map(|d| midnight(d * DAY + DAY / 2, &tz)).filter(|&d| d <= today).unwrap_or(today);
    let want = WANT.with(|w| w.borrow_mut().take()).filter(|(c, _)| *c == id).map(|(_, p)| p);
    let v = V::new(ctx, home, id, cam, name, start);
    v.want.set_value(want);
    follow(v, nav);
    follow_page(v, nav);
    let body = NodeRef::<leptos::html::Div>::new();
    let (block, head) = (NodeRef::<leptos::html::Div>::new(), NodeRef::<leptos::html::Div>::new());
    sticky(v, body, block, head);
    view_of(v, nav, body, block, head)
}

impl V {
    fn new(ctx: Ctx, home: HomeCtx, id: String, cam: Memo<Option<Camera>>, name: Memo<String>, day: Ms) -> Self {
        Self {
            ctx,
            home,
            site: StoredValue::new(home.site.with_untracked(|s| s.id.clone())),
            id: StoredValue::new(id),
            cam,
            name,
            day: RwSignal::new(day),
            mode: RwSignal::new(Mode::Idle),
            frame: RwSignal::new(false),
            slow: RwSignal::new(false),
            ended: RwSignal::new(false),
            note: RwSignal::new(None),
            len: RwSignal::new(None),
            poster: RwSignal::new(None),
            resume: StoredValue::new(false),
            load: RwSignal::new(Load::Loading),
            rows: RwSignal::new(vec![]),
            more: RwSignal::new(vec![]),
            sum: RwSignal::new(None),
            confirm: RwSignal::new(false),
            jobs: RwSignal::new(HashMap::new()),
            files: StoredValue::new_local(HashMap::new()),
            sum_video: StoredValue::new(None),
            video: NodeRef::new(),
            stage: NodeRef::new(),
            player: StoredValue::new_local(None),
            epoch: StoredValue::new(0),
            lgen: StoredValue::new(0),
            sum_day: StoredValue::new(None),
            fails: RwSignal::new(0),
            read_at: RwSignal::new(0),
            list_slow: RwSignal::new(false),
            in_view: RwSignal::new(None),
            want: StoredValue::new(None),
            stick: StoredValue::new(0.0),
        }
    }
}

/// The view's parts: the header, its notices, the stage with the now bar, the day and hour
/// bars, the list; and the settings screen in front when open.
fn view_of(v: V, nav: Nav, body: NodeRef<leptos::html::Div>, block: NodeRef<leptos::html::Div>, head: NodeRef<leptos::html::Div>) -> impl IntoView {
    let (ctx, home, cam, name) = (v.ctx, v.home, v.cam, v.name);
    let state = Memo::new(move |_| cam.with(|c| c.as_ref().map(|c| cam_state(ctx, home, c))));
    let dirty = Memo::new(move |_| ctx.drafts.with(|d| d.contains_key(&v.id.get_value())));
    let keys = move |e: leptos::ev::KeyboardEvent| {
        if e.key() == "Escape" && v.confirm.get_untracked() {
            v.confirm.set(false);
            focus_soon("#cv-del");
        }
    };
    let back = move |_| nav.back.run(());
    view! {
        <section class="camview" style:display=move || if nav.settings.get() { "none" } else { "" } on:keydown=keys>
            <div class="cv-head">
                <div class="r1">
                    <button class="quiet back" on:click=back>"‹ Cameras"</button>
                    <Show when=move || ctx.owner.get() && cam.with(Option::is_some)>
                        <button class="quiet setbtn" id="cv-settings" on:click=move |_| nav.open_settings.run(())>
                            <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
                                <circle cx="12" cy="12" r="3"></circle><circle cx="12" cy="12" r="6.5"></circle>
                                <path d="M12 2v3.5M12 18.5V22M2 12h3.5M18.5 12H22M4.9 4.9l2.5 2.5M16.6 16.6l2.5 2.5M4.9 19.1l2.5-2.5M16.6 7.4l2.5-2.5"></path>
                            </svg>
                            "Settings"
                            <Show when=move || dirty.get()>" "<span class="badge warn">"Not saved"</span></Show>
                        </button>
                    </Show>
                </div>
                <div class="r2">
                    <h1 id="cam-title" tabindex="-1">{name}</h1>
                    {move || state.get().map(|(dot, words, _)| view! {
                        <span class="cv-state" class:ok=dot == super::Dot::Ok class:danger=dot == super::Dot::Danger><i class=dot.class() aria-hidden="true"></i>{words}</span>
                    })}
                </div>
            </div>
            {move || cam.with(Option::is_none).then(|| notice("warn", format!("{} was removed from this home.", name.get()), "Its videos can't be opened from here any more.", Some(("‹ Cameras", nav.back))))}
            {move || (ctx.owner.get() && !ctx.lan.get() && home.offline()).then(|| notice("danger", "The home is offline.".into(), "Videos kept on the server still play. Live video and changes wait until it's back.", None))}
            <div class="cv-body" node_ref=body>
                <div class="cv-stagebox" node_ref=block>
                    {stage(v)}
                    {now_bar(v)}
                </div>
                <div class="cv-list">
                    <div class="cv-listhead" node_ref=head>
                        {day_bar(v)}
                        {hour_bar(v)}
                    </div>
                    <h2 class="sr">{move || format!("Videos on {}", day_label(v.day.get(), &v.tz(), ctx.now.get(), false))}</h2>
                    {list(v)}
                </div>
            </div>
        </section>
        <Show when=move || nav.settings.get() && ctx.owner.get()>
            <CamSettings home=home cam=cam name=name back=nav.close_settings gone=nav.gone />
        </Show>
    }
}

/// What the view follows while open: the camera, the connection, the page being seen, its own
/// day's list, and the settings screen in front of it.
fn follow(v: V, nav: Nav) {
    let ctx = v.ctx;
    // the day's list: on a new day and on each (re)connect
    Effect::new(move |prev: Option<Ms>| {
        let d = v.day.get();
        ctx.connects.track();
        untrack(|| v.read(prev != Some(d)));
        d
    });
    // live on open, when it can: the page may be opening still, with what it saw last time
    Effect::new(move |done: Option<bool>| {
        if done == Some(true) || v.video.get().is_none() {
            return done.unwrap_or(false);
        }
        if done.is_none() {
            focus_soon("#cam-title");
        }
        if !ctx.fresh.get() {
            return false;
        }
        if untrack(|| v.mode.get() != Mode::Idle) {
            // a video was picked meanwhile
        } else if v.can_live(true) {
            v.start_live();
        } else if save_data() && v.can_live(false) {
            v.note.set(Some(note("Pick a video below, or watch live.", "Live doesn't start by itself while your browser saves data.", false, "")));
        }
        true
    });
    // the connection: lost closes a Delete confirm; back, what paused resumes
    Effect::new(move |prev: Option<bool>| {
        let on = ctx.connected.get();
        untrack(|| {
            if !on {
                v.confirm.set(false);
            } else if prev == Some(false) {
                let lost = v.note.with(|n| n.as_ref().is_some_and(|n| n.title == "Not connected" || n.now == "Not connected"));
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
    // the camera: offline, back online, removed
    Effect::new(move |prev: Option<Option<bool>>| {
        let on = v.cam.with(|c| c.as_ref().map(|c| c.online));
        // kept from last time, it says nothing about now
        if !ctx.fresh.get() {
            return prev.flatten();
        }
        untrack(|| {
            let idle = v.mode.get() == Mode::Idle;
            match (prev.flatten(), on) {
                (_, None) => v.stop_live(false),
                (Some(false), Some(true)) if idle && v.note.with(Option::is_none) => {
                    v.note.set(Some(note(format!("{} is back online", v.name.get()), "Watch live to see it now.", false, "")));
                }
                (Some(true), Some(false)) if idle => v.note.set(None),
                _ => {}
            }
        });
        on
    });
    // the home offline (outside): said once
    Effect::new(move |prev: Option<bool>| {
        let off = ctx.owner.get() && !ctx.lan.get() && v.home.offline();
        if off && prev == Some(false) {
            ctx.frame.say("The home is offline.", false);
        }
        off
    });
    // the owner's controls go: an open confirm closes
    Effect::new(move |_| {
        if !ctx.owner.get() {
            v.confirm.set(false);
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

/// What the view follows of the page: its title, the tab hidden and shown, leaving, scrolling.
fn follow_page(v: V, nav: Nav) {
    let ctx = v.ctx;
    // today's list, again every 20 s while seen (and 5 min into the next day)
    let timer = util::Interval::new(20_000, move || {
        if ctx.connected.get_untracked() && visible() && v.day.get_untracked() + DAY + 300_000 > util::now_ms() {
            v.read(false);
        }
    });
    let timer = StoredValue::new_local(Some(timer));
    // the tab's title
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
            if v.day.get_untracked() + DAY > util::now_ms() {
                v.read(false);
            }
        } else if v.mode.get_untracked() == Mode::Live {
            v.stop_live(false);
            v.resume.set_value(true);
        }
    });
    // closing the tab: tell the camera now, not when the connection times out
    let hide = window_event_listener(leptos::ev::pagehide, move |_| v.stop_live(false));
    let scroll = window_event_listener(leptos::ev::scroll, move |_| v.spot());
    on_cleanup(move || {
        for h in [seen, hide, scroll] {
            h.remove();
        }
        timer.set_value(None);
        v.stop_live(false);
        if let Some(u) = v.sum_video.try_get_value().flatten() {
            let _ = web_sys::Url::revoke_object_url(&u);
        }
    });
}

/// `--stick-top`: how far down the sticky parts reach (the stage on a phone held upright, the day
/// and hour bars on a wide screen), kept current as they change size.
fn sticky(v: V, body: NodeRef<leptos::html::Div>, block: NodeRef<leptos::html::Div>, head: NodeRef<leptos::html::Div>) {
    let obs = StoredValue::new_local(None::<util::Observer>);
    Effect::new(move |_| {
        let (Some(body), Some(block), Some(head)) = (body.get(), block.get(), head.get()) else { return };
        let (b, h) = (block.clone(), head.clone());
        let calc = move || {
            let px = if mq("(min-width: 60rem)") {
                h.offset_height()
            } else if mq("(min-height: 30rem)") {
                b.offset_height()
            } else {
                0
            };
            v.stick.set_value(f64::from(px));
            let _ = body.set_attribute("style", &format!("--stick-top:{px}px"));
        };
        calc();
        obs.set_value(util::Observer::new("ResizeObserver", &JsValue::UNDEFINED, &[&block, &head], move |_| calc()));
    });
}

/// The stage: the video, or a picture, with what it is on it.
fn stage(v: V) -> impl IntoView {
    let msg = Memo::new(move |_| v.message());
    let shows = move || v.mode.with(|m| matches!(m, Mode::Past(_) | Mode::Summary(_)));
    let poster = move || if shows() { v.poster.get() } else { v.ctx.pics.latest.with(|m| m.get(&v.id.get_value()).map(|p| p.0.clone())) };
    let dim = move || msg.with(|m| m.as_ref().is_some_and(|m| m.1)) || (v.mode.with(|m| *m == Mode::Live) && !v.frame.get());
    let badge = move || {
        if msg.with(Option::is_some) || !v.frame.get() {
            return None;
        }
        match v.mode.get() {
            Mode::Live => Some((true, "Live".to_string())),
            Mode::Past(p) => Some((false, format!("{} {}", day_label(p.start, &v.tz(), v.ctx.now.get(), false), hm(p.start, &v.tz())))),
            Mode::Summary(_) => Some((false, "Day recap".into())),
            Mode::Idle => None,
        }
    };
    let playing = move |_| {
        if v.frame.get_untracked() {
            return;
        }
        v.frame.set(true);
        match v.mode.get_untracked() {
            Mode::Live => v.ctx.frame.say(format!("Live video from {}.", v.name.get_untracked()), false),
            Mode::Past(p) => v.ctx.frame.say(format!("Playing the {} video.", hm(p.start, &v.tz())), false),
            _ => {}
        }
    };
    let ended = move |_| v.ended.set(v.mode.with_untracked(|m| matches!(m, Mode::Past(_))));
    // the videos before and after the one that ended (same day)
    let ends = move || {
        if !v.ended.get() || v.note.with(Option::is_some) {
            return None;
        }
        let Mode::Past(p) = v.mode.get() else { return None };
        v.rows.with(|r| {
            let i = r.iter().position(|r| r.p.id == p.id)?;
            let (earlier, later) = (r.get(i + 1).cloned(), i.checked_sub(1).and_then(|j| r.get(j).cloned()));
            (earlier.is_some() || later.is_some()).then_some((earlier, later))
        })
    };
    let step = move |r: Row| {
        if !v.rows.with_untracked(|x| x.iter().filter(|x| x.hour == r.hour).take(CAP).any(|x| x.p.id == r.p.id)) {
            v.more.update(|m| m.push(r.hour));
        }
        let id = r.p.id.clone();
        v.play(r.p, false);
        request_animation_frame(move || {
            if let Some(e) = doc().query_selector(&format!("li.row[data-id=\"{id}\"]")).ok().flatten() {
                let o = web_sys::ScrollIntoViewOptions::new();
                o.set_block(web_sys::ScrollLogicalPosition::Nearest);
                e.scroll_into_view_with_scroll_into_view_options(&o);
            }
        });
    };
    let full = move |_| {
        if let (Some(s), Some(x)) = (v.stage.get_untracked(), v.video.get_untracked()) {
            fill_screen(&s, &x);
        }
    };
    view! {
        <div class="stage" node_ref=v.stage>
            <video node_ref=v.video playsinline muted on:playing=playing on:ended=ended on:seeking=move |_| v.ended.set(false)></video>
            {move || (!v.frame.get()).then(|| poster().map(|u| view! { <img class="poster" src=u alt="" /> }))}
            <div class="dim" class:on=dim></div>
            {move || badge().map(|(live, t)| view! { <span class="pbadge" class:live=live>{t}</span> })}
            <Show when=move || shows() && v.frame.get()>
                <PlayBar video=v.video whole=v.stage len=Signal::derive(move || v.len.get().map(|s| s as f64)) quiet=Signal::derive(move || ends().is_some() || msg.with(Option::is_some)) />
            </Show>
            {move || msg.get().map(|(n, _)| view! {
                <div class="msg">
                    <p class="t">{n.title}</p>
                    {(!n.line.is_empty()).then(|| view! { <p>{n.line}</p> })}
                    {n.retry.then(|| view! { <button class="onpic" on:click=move |_| v.retry()>"Try again"</button> })}
                </div>
            })}
            {move || ends().map(|(earlier, later)| view! {
                <div class="msg ends">
                    {earlier.map(|r| view! { <button class="onpic" on:click=move |_| step(r.clone())>"‹ Earlier video"</button> })}
                    {later.map(|r| view! { <button class="onpic" on:click=move |_| step(r.clone())>"Later video ›"</button> })}
                </div>
            })}
            <Show when=move || v.mode.with(|m| *m == Mode::Live) && v.frame.get() && msg.with(Option::is_none)>
                <button class="fs" aria-label="Full screen" on:click=full>
                    <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
                        <path d="M4 9V4h5M15 4h5v5M20 15v5h-5M9 20H4v-5"></path>
                    </svg>
                </button>
            </Show>
        </div>
    }
}

/// The line under the stage: what it shows, and the live toggle.
fn now_bar(v: V) -> impl IntoView {
    let bar = Memo::new(move |_| v.now_bar());
    let live = move || v.mode.with(|m| *m == Mode::Live);
    let talks = Memo::new(move |_| v.ctx.owner.get() && !util::in_app() && v.cam.with(|c| c.as_ref().is_some_and(|c| c.talks)));
    // why live can't start, when a video of the day hides the stage's own message about it
    let why = Memo::new(move |_| v.mode.with(|m| matches!(m, Mode::Past(_) | Mode::Summary(_))).then(|| v.blocked().map(|n| n.now)).flatten());
    view! {
        <div class="nowbar">
            <div class="nowtext">
                <p class="now" class:live=move || live() && v.frame.get()>
                    <b>{move || bar.get().0}</b>{move || bar.get().1}
                </p>
                {move || why.get().map(|w| view! { <p class="why" id="cv-why">{w}</p> })}
            </div>
            <button class=move || if live() { "secondary" } else { "" } disabled=move || !live() && v.blocked().is_some()
                aria-describedby=move || why.with(Option::is_some).then_some("cv-why") on:click=move |_| v.toggle()>
                {move || if live() { "Stop live" } else { "Watch live" }}
            </button>
        </div>
        // the app has no microphone (and says so in the store)
        <Show when=move || live() && talks.get()>
            <Talk site=v.site() id=v.id.get_value() name=v.name />
        </Show>
    }
}

/// ‹ · the day ▾ · › · Today
fn day_bar(v: V) -> impl IntoView {
    let tz = v.tz();
    let today = Memo::new(move |_| v.today());
    let is_today = move || v.day.get() >= today.get();
    let off = move || v.cam.with(Option::is_none);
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
        if let Some(d) = parse_day(&event_target_value(&e)) {
            v.set_day(midnight(d * DAY + DAY / 2, &tz));
        }
    };
    let ymd = move |d: Ms| stamp(d, &v.tz(), false);
    let step = move |back: bool| {
        let d = v.day.get_untracked();
        v.set_day(midnight(if back { d - DAY / 2 } else { d + DAY + DAY / 2 }, &v.tz()));
    };
    view! {
        <div class="daybar">
            <button class="secondary sq" aria-label="Previous day" disabled=off on:click=move |_| step(true)>"‹"</button>
            <button class="secondary daylabel" disabled=off on:click=pick>
                {move || day_label(v.day.get(), &v.tz(), v.ctx.now.get(), false)}
                <span aria-hidden="true">" ▾"</span>
            </button>
            <input type="date" class="datepick" tabindex="-1" aria-hidden="true" node_ref=input
                max=move || ymd(today.get()) prop:value=move || ymd(v.day.get()) on:change=chosen />
            <button class="secondary sq" aria-label="Next day" disabled=move || is_today() || off() on:click=move |_| step(false)>"›"</button>
            <Show when=move || !is_today()>
                <button class="quiet" disabled=off on:click=move |_| v.set_day(today.get_untracked())>"Today"</button>
            </Show>
        </div>
    }
}

/// The day at a glance: videos per hour, and a way to jump to one.
fn hour_bar(v: V) -> impl IntoView {
    let counts = Memo::new(move |_| {
        let mut c = [0usize; 24];
        v.rows.with(|r| r.iter().for_each(|r| c[r.hour] += 1));
        c
    });
    // today: the hour and minute now (the bar ends there); a past day: none
    let now = Memo::new(move |_| {
        let (d, now) = (v.day.get(), v.ctx.now.get().max(util::now_ms()));
        (d + DAY > now).then(|| ((now - d) / 60_000).clamp(0, 1439) as usize)
    });
    let tab = RwSignal::new(None::<usize>);
    let drag = StoredValue::new(None::<usize>);
    let down = move |e: leptos::ev::PointerEvent| {
        if e.button() != 0 {
            return;
        }
        if let Some(el) = e.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) {
            let _ = el.set_pointer_capture(e.pointer_id());
        }
        let h = hour_at(&e);
        drag.set_value(Some(h));
        v.jump(h, true);
    };
    let moved = move |e: leptos::ev::PointerEvent| {
        let h = hour_at(&e);
        if drag.get_value().is_some_and(|d| d != h) {
            drag.set_value(Some(h));
            v.jump(h, false);
        }
    };
    let keys = move |e: leptos::ev::KeyboardEvent| {
        let hs: Vec<usize> = (0..24).filter(|&h| counts.with_untracked(|c| c[h] > 0)).collect();
        let Some(last) = hs.len().checked_sub(1) else { return };
        let cur = tab.get_untracked().or_else(|| v.in_view.get_untracked());
        let i = hs.iter().position(|&h| Some(h) == cur).unwrap_or(0);
        let to = match e.key().as_str() {
            "ArrowLeft" => i.saturating_sub(1),
            "ArrowRight" => (i + 1).min(last),
            "Home" => 0,
            "End" => last,
            _ => return,
        };
        e.prevent_default();
        tab.set(Some(hs[to]));
        focus(&format!("#cv-hb{}", hs[to]));
    };
    // Enter or Space on an hour (a click with no pointer): there, and to its first video
    let pressed = move |e: leptos::ev::MouseEvent, h: usize| {
        if util::get(&e, "detail").as_f64() == Some(0.0)
            && let Some(to) = v.jump(h, true)
        {
            focus_soon(format!("#cv-h{to} .rowbtn"));
        }
    };
    let tab_of = move |h: usize| {
        let t = tab.get().or_else(|| v.in_view.get()).or_else(|| (0..24).rev().find(|&x| counts.with(|c| c[x] > 0)));
        if t == Some(h) { 0 } else { -1 }
    };
    let cols = move || {
        if v.load.get() != Load::Ready {
            return (0..24).map(|_| view! { <span class="sk"></span> }.into_any()).collect_view();
        }
        let (c, now) = (counts.get(), now.get());
        let max = c.iter().copied().max().unwrap_or(1).max(1);
        (0..24)
            .map(|h| {
                if c[h] > 0 {
                    let label = format!("{}, {}", hour_label(h), videos(c[h]).to_lowercase());
                    view! {
                        <button class="bare hb" id=format!("cv-hb{h}") data-h=h tabindex=move || tab_of(h) aria-label=label class:in=move || v.in_view.get() == Some(h)
                            on:click=move |e| pressed(e, h)>
                            <i style:height=format!("{}px", 6 + 32 * c[h] / max)></i>
                        </button>
                    }
                    .into_any()
                } else if now.is_none_or(|m| h <= m / 60) {
                    view! { <span class="tick"></span> }.into_any()
                } else {
                    view! { <span></span> }.into_any()
                }
            })
            .collect_view()
    };
    view! {
        {hour_caption(v)}
        <div class="hours" class:loading=move || v.load.get() != Load::Ready role="group" aria-label="Jump to an hour"
            on:pointerdown=down on:pointermove=moved on:pointerup=move |_| drag.set_value(None) on:pointercancel=move |_| drag.set_value(None) on:keydown=keys>
            {cols}
            {move || now.get().map(|m| view! { <i class="nowline" style:left=format!("{:.2}%", m as f64 / 14.4)></i> })}
        </div>
        <div class="hourlab" aria-hidden="true">{[0, 6, 12, 18].map(|h| view! { <span>{move || hour_short(h)}</span> })}</div>
    }
}

/// The hour under the pointer, on the hour bar.
fn hour_at(e: &leptos::ev::PointerEvent) -> usize {
    let Some(el) = e.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) else { return 0 };
    let r = el.get_bounding_client_rect();
    ((e.client_x() - r.left()) / r.width().max(1.0) * 24.0).floor().clamp(0.0, 23.0) as usize
}

/// Over the hour bar: how many videos, and (when it matters) that times are the home's, or
/// that the list couldn't be read again.
fn hour_caption(v: V) -> impl IntoView {
    let caption = move || match v.load.get() {
        Load::Loading if v.list_slow.get() => "Loading…".to_string(),
        Load::Loading | Load::Lost => String::new(),
        Load::Failed(_) => "Couldn't load".into(),
        Load::Ready => videos(v.rows.with(Vec::len)),
    };
    let right = move || {
        let d = v.day.get();
        if v.fails.get() >= 2 {
            format!("Couldn't update. Showing {}.", hm(v.read_at.get(), &v.tz()))
        } else if midnight(d + DAY / 2, &v.tz()) != midnight(d + DAY / 2, "") {
            "Times are home time.".into()
        } else {
            String::new()
        }
    };
    view! { <div class="hourcap"><span>{caption}</span><span>{right}</span></div> }
}

/// The day's videos: skeleton, problem panels, the summary row and the hour groups.
fn list(v: V) -> impl IntoView {
    let load = Memo::new(move |_| v.load.get());
    let day_words = move || day_label(v.day.get(), &v.tz(), v.ctx.now.get(), true);
    let panel = move |title: String, line: String, retry: bool| {
        view! {
            <div class="empty">
                <h3 id="cv-empty" tabindex="-1">{title}</h3>
                <p>{line}</p>
                {retry.then(|| view! { <button class="secondary" on:click=move |_| v.read(true)>"Try again"</button> })}
            </div>
        }
    };
    let groups = Memo::new(move |_| {
        let mut h: Vec<usize> = v.rows.with(|r| r.iter().map(|r| r.hour).collect());
        h.dedup();
        h
    });
    let empty = move || {
        if v.rows.with(|r| !r.is_empty()) {
            return None;
        }
        let name = v.name.get();
        let (t, l) = if v.day.get() >= v.today() {
            let online = v.cam.with(|c| c.as_ref().is_some_and(|c| c.online));
            (
                "No videos yet today".to_string(),
                if online { format!("{name} records a video when something moves. Watch live to see it now.") } else { format!("{name} is offline, so it isn't recording.") },
            )
        } else if v.sum.with(Option::is_some) {
            (format!("The videos from {} are gone", day_words()), "They were deleted to make room or by the owner. The day recap above is kept.".into())
        } else {
            (format!("No videos on {}", day_words()), format!("Nothing moved in front of {name} that day, or its videos were deleted to make room."))
        };
        Some(panel(t, l, false))
    };
    move || match load.get() {
        Load::Loading => view! {
            <ul class="rows sk-rows" aria-hidden="true">
                {(0..5).map(|_| view! { <li class="row"><span class="thumb sk"></span><span class="txt"><i class="sk"></i><i class="sk"></i></span></li> }).collect_view()}
            </ul>
        }
        .into_any(),
        Load::Lost => panel("Not connected".into(), "The videos show when the connection is back.".into(), false).into_any(),
        Load::Failed(e) => panel(format!("Couldn't load the videos for {}", day_words()), format!("⚠ {}.", cap(&e)), true).into_any(),
        Load::Ready => view! {
            <SumRow v=v />
            {empty}
            <For each=move || groups.get() key=|h| *h let:h>
                <Group v=v h=h />
            </For>
        }
        .into_any(),
    }
}

#[component]
fn Group(v: V, h: usize) -> impl IntoView {
    let all = Memo::new(move |_| v.rows.with(|r| r.iter().filter(|x| x.hour == h).cloned().collect::<Vec<_>>()));
    let open = move || v.more.with(|m| m.contains(&h));
    let n = move || all.with(Vec::len);
    let shown = move || all.with(|a| a.iter().take(if open() { usize::MAX } else { CAP }).cloned().collect::<Vec<_>>());
    let more = move |_| {
        v.more.update(|m| m.push(h));
        focus_soon(format!("#cv-h{h} li:nth-child({}) .rowbtn", CAP + 1));
    };
    view! {
        <section class="hour" id=format!("cv-h{h}") data-h=h>
            <h3><span>{move || hour_label(h)}</span><span class="n">{move || videos(n()).to_lowercase()}</span></h3>
            <ul class="rows">
                <For each=shown key=|r| (r.p.id.clone(), r.p.rev, r.p.open) let:r>
                    <VRow v=v r=r />
                </For>
            </ul>
            {move || (n() > CAP && !open()).then(|| view! { <button class="quiet more" on:click=more>{format!("Show {} more from {}", n() - CAP, hour_label(h))}</button> })}
        </section>
    }
}

/// A row's picture: fetched once the row comes near the screen, the movement boxes over it.
fn thumb(v: V, hash: Option<String>, boxes: Vec<[f32; 4]>) -> impl IntoView {
    let pic = RwSignal::new(None::<String>);
    let el = NodeRef::<leptos::html::Span>::new();
    let watcher = StoredValue::new_local(None::<util::Observer>);
    let near = RwSignal::new(false);
    Effect::new(move |_| {
        let Some(e) = el.get() else { return };
        let o = js_sys::Object::new();
        util::set(&o, "rootMargin", "100% 0px");
        watcher.set_value(util::Observer::new("IntersectionObserver", &o, &[&e], move |entries| {
            if entries.iter().any(|x| util::get(&x, "isIntersecting").is_truthy()) && near.try_get_untracked() == Some(false) {
                near.set(true);
            }
        }));
    });
    // once near, and once there's a connection to ask
    Effect::new(move |_| {
        v.ctx.connects.track();
        if !near.get() || pic.with_untracked(Option::is_some) {
            return;
        }
        let Some(h) = hash.clone() else { return pic.set(Some(String::new())) };
        let Some(c) = v.client() else { return };
        spawn_local(async move {
            let u = v.ctx.pics.url(&c, &h).await;
            pic.try_set(Some(u.unwrap_or_default()));
        });
    });
    view! {
        <span class="thumb" class:sk=move || pic.with(Option::is_none) node_ref=el>
            {move || pic.get().map(|u| if u.is_empty() {
                view! { <span class="none">"No picture"</span> }.into_any()
            } else {
                view! {
                    <img src=u alt="" on:error=move |_| pic.set(Some(String::new())) />
                    {boxes.iter().map(|b| view! { <i class="box" style=format!("left:{:.1}%;top:{:.1}%;width:{:.1}%;height:{:.1}%", b[0], b[1], b[2], b[3])></i> }).collect_view()}
                }
                .into_any()
            })}
        </span>
    }
}

/// A row's message line: progress, done, or what went wrong.
fn job_line(job: Memo<Job>) -> impl IntoView {
    move || job.with(|j| (!j.line.is_empty()).then(|| view! { <p class=format!("rowmsg {}", j.tone)>{j.line.clone()}</p> }))
}

#[component]
fn VRow(v: V, r: Row) -> impl IntoView {
    let Row { p, time, .. } = r;
    let id = p.id.clone();
    let sel = {
        let id = id.clone();
        Memo::new(move |_| v.mode.with(|m| matches!(m, Mode::Past(q) if q.id == id)))
    };
    let job = {
        let id = id.clone();
        Memo::new(move |_| v.jobs.with(|j| j.get(&id).cloned().unwrap_or_default()))
    };
    let secs = ((p.end - p.start) / 1000).max(1);
    let seen = seen_words(&p);
    let (open, large) = (p.open, p.kind == "large");
    // an open record: still recording, or cut short (the camera went away before closing it)
    let cut = {
        let p = p.clone();
        let m = Memo::new(move |_| open && !v.recording(&p));
        move || m.get()
    };
    let label = {
        let (time, seen) = (time.clone(), seen.clone());
        move || {
            let what = if !open {
                format!("{} of movement", length(secs, true))
            } else if cut() {
                "cut short".into()
            } else {
                "recording now".into()
            };
            let seen = if seen.is_empty() { String::new() } else { format!("{seen}, ") };
            format!("{time}, {seen}{what}{}{}", if large { ", close to the camera" } else { "" }, if sel.get() { ", playing" } else { "" })
        }
    };
    let play = {
        let p = p.clone();
        move |_| v.play(p.clone(), false)
    };
    let pic = thumb(v, p.picture.clone(), boxes(&p));
    let drawer = {
        let time = time.clone();
        move || sel.get().then(|| drawer(v, p.clone(), time.clone(), job, cut))
    };
    view! {
        <li class="row" class:sel=sel data-id=id>
            <button class="bare rowbtn" aria-current=move || sel.get().then_some("true") aria-label=label on:click=play>
                {pic}
                <span class="txt">
                    <b>{time}<Show when=move || sel.get()><span class="playing">" · Playing"</span></Show></b>
                    {(!seen.is_empty()).then(|| view! { <span class="l2 seen">{seen}</span> })}
                    {move || if !open {
                        view! { <span class="l2">{format!("{} of movement", length(secs, false))}</span> }.into_any()
                    } else if cut() {
                        view! { <span class="l2">"Cut short"</span> }.into_any()
                    } else {
                        view! { <span class="badge ok">"Recording now"</span> }.into_any()
                    }}
                    {large.then(|| view! { <span class="badge neutral">"Close to the camera"</span> })}
                </span>
            </button>
            {job_line(job)}
            {drawer}
        </li>
    }
}

/// What was recognised in a recording: "Pet", "Person and Pet"; empty: nothing, or nobody looked.
fn seen_words(p: &Period) -> String {
    let seen: Vec<String> = p.look.iter().flat_map(|l| &l.seen).map(|s| s.what.name().into()).collect();
    and(&seen)
}

/// The playing row's actions: Save video, Share, Delete (the owner), or Delete's confirm.
fn drawer(v: V, p: Period, time: String, job: Memo<Job>, cut: impl Fn() -> bool + Send + Sync + 'static) -> impl IntoView {
    let ctx = v.ctx;
    let off = move || !ctx.connected.get() || v.cam.with(Option::is_none);
    let busy = move || job.with(|j| !j.busy.is_empty());
    let label = |what: &str| format!("{what} the {time} video");
    let (sl, shl, dl) = (label("Save"), label("Share"), label("Delete"));
    let cut = std::sync::Arc::new(cut);
    move || {
        let (p, time, sl, shl, dl, cut) = (p.clone(), time.clone(), sl.clone(), shl.clone(), dl.clone(), cut.clone());
        // an open period's drawer explains why it can't be saved yet
        let explain = p.open.then(|| {
            let line =
                move || if cut() { format!("This video was cut short when {} stopped recording, so it can't be saved.", v.name.get()) } else { "You can save it when it's done recording.".into() };
            view! { <p>{line}</p> }
        });
        if v.confirm.get() && ctx.owner.get() {
            // the line stays and the question is at least a tap tall, so the danger button never
            // sits where the first Delete was (a double tap can't confirm)
            return view! {
                <div class="drawer ask">
                    {explain}
                    <p class="q">"Delete this video everywhere? It can't be undone."</p>
                    <button class="danger" disabled=move || busy() || off() aria-busy=move || busy().to_string() on:click=move |_| v.delete(p.clone(), time.clone())>
                        {move || if busy() { "Deleting…" } else { "Delete" }}
                    </button>
                    <button class="quiet" id="cv-cancel" disabled=busy on:click=move |_| { v.confirm.set(false); focus_soon("#cv-del"); }>"Cancel"</button>
                </div>
            }
            .into_any();
        }
        let actions = if let Some(explain) = explain {
            explain.into_any()
        } else {
            let (p2, t2) = (p.clone(), time.clone());
            let share = can_share().then(|| {
                let (sl, p, t) = (shl.clone(), p.clone(), time.clone());
                let name = v.name.get_untracked();
                let title = format!("{name} {} {t}", day_label(p.start, &v.tz(), util::now_ms(), false));
                let ready = move || job.with(|j| j.ready);
                view! {
                    <button class=move || if ready() { "share" } else { "secondary share" } disabled=move || off() || busy() aria-busy=move || busy().to_string() aria-label=sl
                        on:click=move |_| {
                            let (p, file) = (p.clone(), util::file_name(&name, &stamp(p.start, &v.tz(), true), "mp4"));
                            v.share(p.id.clone(), title.clone(), async move || Ok(util::file(&v.video_bytes(&p).await?, &file, "video/mp4").into_iter().collect()));
                        }>
                        {move || if job.with(|j| j.busy == "Preparing…") { "Preparing…" } else if ready() { "Share now" } else { "Share" }}
                    </button>
                }
            });
            view! {
                <button class="secondary" disabled=move || off() || busy() aria-busy=move || busy().to_string() aria-label=sl on:click=move |_| v.save(p2.clone(), t2.clone())>
                    {move || if job.with(|j| j.busy == "Saving…") { "Saving…" } else { "Save video" }}
                </button>
                {share}
            }
            .into_any()
        };
        view! {
            <div class="drawer">
                {move || off().then(|| view! { <p>"You can do this when the connection is back."</p> })}
                {actions}
                <Show when=move || ctx.owner.get()>
                    <button class="danger-secondary" id="cv-del" disabled=off aria-label=dl.clone() on:click=move |_| { v.confirm.set(true); focus_soon("#cv-cancel"); }>"Delete"</button>
                </Show>
            </div>
        }
        .into_any()
    }
}

/// This browser can hand a video file to the share sheet.
fn can_share() -> bool {
    thread_local! { static CAN: bool = util::file(&[], "v.mp4", "video/mp4").is_some_and(|f| util::can_share(&[f])) }
    CAN.with(|c| *c)
}

/// The day recap, as a row above the hours.
#[component]
fn SumRow(v: V) -> impl IntoView {
    let job = Memo::new(move |_| v.jobs.with(|j| j.get("summary").cloned().unwrap_or_default()));
    move || {
        v.sum.get().map(|s| {
            let sel = Memo::new(move |_| v.mode.get() == Mode::Summary(s.day));
            let has_video = s.video.is_some();
            let (name, tz) = (v.name.get_untracked(), v.tz());
            let file = move |ext| recap_file(&name, s.day, &tz, ext);
            let (pic, vid) = (file("jpg"), file("mp4"));
            let url = s.url.clone().unwrap_or_default();
            let save_pic = {
                let url = url.clone();
                move |_| {
                    util::save(&url, &pic);
                    v.done("summary", "✓ Saved to your downloads.", "The day recap picture is saved to your downloads.".into());
                }
            };
            let save_vid = move |_| {
                let vid = vid.clone();
                spawn_local(async move {
                    match v.summary_url().await {
                        Ok(u) => {
                            util::save(&u, &vid);
                            v.done("summary", "✓ Saved to your downloads.", "The day recap video is saved to your downloads.".into());
                        }
                        Err(e) => v.failed("summary", "save", &e),
                    }
                });
            };
            let sh = s.clone();
            let share = move |_| {
                let (pic_name, vid_name, s) = (file("jpg"), file("mp4"), sh.clone());
                let title = format!("{} {}", v.name.get_untracked(), day_label(s.day, &v.tz(), util::now_ms(), false));
                v.share("summary".into(), title, async move || {
                    let c = v.client().ok_or("disconnected")?;
                    let mut files = vec![];
                    if let Some(h) = s.pic {
                        files.extend(util::file(&c.fetch(&h).await?, &pic_name, "image/jpeg"));
                    }
                    if let Some(h) = s.video {
                        files.extend(util::file(&v.summary_bytes(&h, s.day).await?, &vid_name, "video/mp4"));
                    }
                    Ok(files)
                });
            };
            let busy = move || job.with(|j| !j.busy.is_empty());
            let ready = move || job.with(|j| j.ready);
            view! {
                <div class="row sum" class:sel=sel data-id="summary">
                    <button class="bare rowbtn" aria-current=move || sel.get().then_some("true")
                        aria-label=if has_video { "Day recap, 10 second video" } else { "Day recap, picture of the day" } on:click=move |_| v.play_summary()>
                        <span class="thumb">{s.url.clone().map(|u| view! { <img src=u alt="" /> })}</span>
                        <span class="txt">
                            <b>"Day recap"<Show when=move || sel.get()><span class="playing">" · Playing"</span></Show></b>
                            <span class="l2">{if has_video { "10\u{a0}s video of the day" } else { "Picture of the day" }}</span>
                        </span>
                    </button>
                    {job_line(job)}
                    <Show when=move || sel.get()>
                        <div class="drawer">
                            {has_video.then(|| view! { <button class="secondary" disabled=busy on:click=save_vid.clone()>"Save video"</button> })}
                            <button class="secondary" disabled=busy on:click=save_pic.clone()>"Save picture"</button>
                            {can_share().then(|| view! {
                                <button class=move || if ready() { "share" } else { "secondary share" } disabled=busy on:click=share.clone()>
                                    {move || if busy() { "Preparing…" } else if ready() { "Share now" } else { "Share" }}
                                </button>
                            })}
                            <a class="button quiet" href=url.clone() target="_blank" aria-label="Open picture (opens in a new tab)">"Open picture"</a>
                        </div>
                    </Show>
                </div>
            }
        })
    }
}
