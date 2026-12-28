//! What the owner sets: each choice saves itself, says so beside it, and can be undone (DESIGN, R5
//! and R6). First how that works, for a camera, a home and the account alike, and the controls they
//! share; then a camera's settings. The page around them is prefs.rs.

use crate::locales::{fill, w};

use std::pin::pin;

use domain::{Between, Camera, CameraSettings, Orientation, Retention, StoragePlaces};
use futures::future::{Either, join_all, select};
use leptos::prelude::*;
use leptos::task::spawn_local;
use protocol::Action;

use super::health::computer_offline;
use super::parts::{Ask, Header, and};
use super::place::PlaceSetting;
use super::talk::VoiceFields;
use super::wifi::WifiSetting;
use super::{Ctx, HomeCtx, focus_soon, icon};
use crate::client::Client;
use crate::layer::Layer;
use crate::util::{self, Res};
use crate::{Banner, Tone};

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
            Self::Removed(name) => fill(w().camera_settings.was_removed, &[("name", &name)]),
            Self::Moved(name, to) => fill(w().settings.is_in_now, &[("name", &name), ("to", &to)]),
        }
    }

    /// The notice on the page behind: tone, line 1, line 2.
    pub(super) fn notice(&self) -> (&'static str, String, String) {
        let more = match self {
            Self::Removed(_) => w().camera_settings.to_have_it_back_start,
            Self::Moved(..) => w().retention.with_all_its_videos_its,
        };
        ("ok", self.said(), more.into())
    }
}

/// A camera as an owner action names it: through the cloud, with its home.
pub(super) fn camera_ref(c: &Client, home_id: &str, id: &str) -> String {
    if c.is_lan() { id.to_string() } else { format!("{home_id}/{id}") }
}

/// Why something didn't work, in a sentence of ours: a server's own words may be anything, and may
/// speak of plans where that can't be said.
pub(super) fn why(e: &str) -> String {
    let l = e.to_lowercase();
    if cut_off(e) {
        w().settings.the_connection_was_lost_try.into()
    } else if l.contains("offline") {
        w().settings.the_home_computer_is_offline.into()
    } else if let Some(s) = l.split_once("wait ").filter(|_| l.contains("too many")).map(|x| x.1) {
        fill(w().settings.too_many_wrong_tries_wait, &[("value", &s.trim_end_matches('.'))])
    } else if l.contains("owner password") || l.contains("owner login") || l.contains("log in") {
        w().settings.your_login_ended_log_in.into()
    } else if l.contains("plan") {
        w().settings.this_account_cant_do_that.into()
    } else if l.contains("1 to 80") {
        w().settings.that_name_is_too_long.into()
    } else {
        w().settings.something_went_wrong_try_again.into()
    }
}

/// No answer came, so it may have been done all the same.
fn cut_off(e: &str) -> bool {
    let l = e.to_lowercase();
    l == "disconnected" || l.contains("fetch") || l.contains("network")
}

// ---- a choice that saves itself

/// One field's new value.
pub(super) trait Change: Clone + PartialEq + Send + Sync + 'static {
    /// what the field is part of
    type Of: Clone + PartialEq + Default + Send + Sync + 'static;
    fn put(&self, v: &mut Self::Of);
    /// the same field as it is in `v`: what Undo puts back
    fn now(&self, v: &Self::Of) -> Self;
    /// the field, and what it's called in a sentence ("quality")
    fn field(&self) -> (u8, &'static str);
}

type Of<S> = <<S as Store>::C as Change>::Of;

/// Where settings are: as the newest list says, sent, and read again.
pub(super) trait Store: Clone + Send + Sync + 'static {
    type C: Change;
    fn ctx(&self) -> Ctx;
    /// none: it isn't there any more
    fn read(&self) -> Option<Of<Self>>;
    async fn send(&self, v: Of<Self>) -> Res<()>;
    /// read again what [`Self::read`] tells; false if that failed
    async fn again(&self) -> bool {
        self.ctx().reload().await
    }
    /// whose settings: "Kitchen"; and the address where they are
    fn whose(&self) -> (String, String);
    /// a home computer keeps them (an old one drops what it doesn't know)
    fn at_home(&self) -> bool {
        false
    }
    /// who gets it only later, being offline
    fn later(&self, _c: &Self::C) -> Option<String> {
        None
    }
}

/// How saving one field goes.
#[derive(Clone, PartialEq, Eq, Debug)]
enum How {
    Saving,
    /// no answer in 15 s
    Slow,
    /// who gets it later
    Saved(Option<String>),
    /// the connection was lost meanwhile: the next list says
    Unknown,
    Failed(String),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Choice,
    /// asked first: what it deleted doesn't come back, so neither does an Undo
    Asked,
    Undo,
}

#[derive(Clone, PartialEq)]
struct Note<C> {
    want: C,
    how: How,
    undo: Option<C>,
    kind: Kind,
}

/// The choices about one thing (a camera, a home, the account): shown at once, sent one request at a
/// time and built on the newest settings read, "Saved" only once the list read afterwards has them.
pub(super) struct Saver<S: Store> {
    store: StoredValue<S>,
    stored: Memo<Of<S>>,
    /// chosen, not known to be kept yet: one for each field
    chosen: RwSignal<Vec<S::C>>,
    notes: RwSignal<Vec<Note<S::C>>>,
    /// what is on its way
    sent: StoredValue<Vec<S::C>>,
    busy: StoredValue<bool>,
    /// the newest request: an older one's answer doesn't count any more
    turn: StoredValue<u32>,
    /// the lists read when the connection was lost
    lost_at: StoredValue<u32>,
}

#[allow(clippy::expl_impl_clone_on_copy, reason = "a store itself isn't Copy; what the saver keeps of it is")]
impl<S: Store> Clone for Saver<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S: Store> Copy for Saver<S> {}

impl<S: Store> Saver<S> {
    pub(super) fn new(store: S) -> Self {
        let ctx = store.ctx();
        let from = store.clone();
        let s = Self {
            store: StoredValue::new(store),
            stored: Memo::new(move |was: Option<&Of<S>>| from.read().or_else(|| was.cloned()).unwrap_or_default()),
            chosen: RwSignal::new(vec![]),
            notes: RwSignal::new(vec![]),
            sent: StoredValue::new(vec![]),
            busy: StoredValue::new(false),
            turn: StoredValue::new(0),
            lost_at: StoredValue::new(0),
        };
        // connected again: the list says what became of it
        Effect::new(move |_| {
            let n = ctx.listed.get();
            if n != s.lost_at.get_value() && s.notes.with_untracked(|v| v.iter().any(|n| n.how == How::Unknown)) {
                s.look_again();
            }
        });
        // left the page: what waits is sent
        on_cleanup(move || s.leave());
        s
    }

    /// As it is, with what was just chosen.
    pub(super) fn now(self) -> Of<S> {
        let mut v = self.stored.get();
        self.chosen.with(|c| c.iter().for_each(|c| c.put(&mut v)));
        v
    }

    pub(super) fn get<T: Send + Sync + PartialEq + 'static>(self, f: impl Fn(&Of<S>) -> T + Send + Sync + 'static) -> Signal<T> {
        Memo::new(move |_| f(&self.now())).into()
    }

    pub(super) fn choose(self, c: S::C) {
        self.pick(c, Kind::Choice);
    }

    /// After a question ([`Question`]).
    pub(super) fn choose_asked(self, c: S::C) {
        self.pick(c, Kind::Asked);
    }

    fn pick(self, c: S::C, kind: Kind) {
        let was = c.now(&untrack(|| self.now()));
        if was == c {
            return;
        }
        let field = c.field().0;
        self.notes.update(|v| {
            // tapped quickly: Undo goes back to before the first
            let open = v.iter().find(|n| n.want.field().0 == field && matches!(n.how, How::Saving | How::Slow | How::Unknown));
            let undo = open.and_then(|n| n.undo.clone()).unwrap_or(was);
            // the last thing done is the one to undo
            v.retain(|n| n.want.field().0 != field && !matches!(n.how, How::Saved(_)));
            v.push(Note { undo: (kind == Kind::Choice && undo != c).then_some(undo), want: c.clone(), how: How::Saving, kind });
        });
        self.chosen.update(|v| {
            v.retain(|x| x.field().0 != field);
            v.push(c);
        });
        self.go();
    }

    fn mark(self, of: &[S::C], how: &How) {
        self.notes.try_update(|v| v.iter_mut().filter(|n| of.contains(&n.want)).for_each(|n| n.how = how.clone()));
    }

    /// These are settled, one way or the other: the list alone says how they are.
    fn settle(self, of: &[S::C]) {
        self.chosen.try_update(|v| v.retain(|c| !of.contains(c)));
    }

    fn go(self) {
        if self.busy.get_value() {
            return;
        }
        self.busy.set_value(true);
        self.turn.update_value(|t| *t += 1);
        let (mine, store) = (self.turn.get_value(), self.store.get_value());
        let ctx = store.ctx();
        spawn_local(async move {
            // what was chosen meanwhile goes as one
            while let Some(batch) = self.chosen.try_get_untracked().filter(|b| !b.is_empty()) {
                let Some(mut v) = untrack(|| store.read()) else { break };
                for c in &batch {
                    c.put(&mut v);
                }
                self.sent.set_value(batch.clone());
                self.mark(&batch, &How::Saving);
                self.wait_long(mine, batch.clone());
                let r = store.send(v).await;
                match self.turn.try_get_value() {
                    // the page is gone: its next one says what failed
                    None => {
                        return if let Err(e) = r {
                            lost(&store, &batch, cut_off(&e));
                        };
                    }
                    Some(t) if t != mine => return,
                    Some(_) => {}
                }
                match r {
                    Ok(()) => {
                        let left = still_missing(&store, &batch).await;
                        if self.turn.try_get_value() != Some(mine) {
                            return;
                        }
                        let Some(left) = left else {
                            self.unknown(&batch);
                            break;
                        };
                        self.settle(&batch);
                        for c in &batch {
                            let how = if left.contains(c) { How::Failed(not_kept(&store)) } else { How::Saved(untrack(|| store.later(c))) };
                            self.mark(std::slice::from_ref(c), &how);
                        }
                        ctx.frame.say(if left.is_empty() { w().settings.saved.into() } else { not_kept(&store) }, !left.is_empty());
                    }
                    Err(e) if cut_off(&e) => {
                        self.unknown(&batch);
                        break;
                    }
                    Err(e) => {
                        self.settle(&batch);
                        self.mark(&batch, &How::Failed(why(&e)));
                        ctx.frame.say(fill(w().settings.that_wasnt_saved, &[("value", &why(&e))]), true);
                    }
                }
            }
            self.sent.try_set_value(vec![]);
            self.busy.try_set_value(false);
        });
    }

    fn unknown(self, batch: &[S::C]) {
        self.mark(batch, &How::Unknown);
        let n = self.store.with_value(|s| s.ctx().listed.get_untracked());
        self.lost_at.set_value(n);
    }

    fn wait_long(self, mine: u32, batch: Vec<S::C>) {
        spawn_local(async move {
            util::sleep(15_000).await;
            if self.turn.try_get_value() == Some(mine) && self.busy.get_value() && self.sent.with_value(|s| *s == batch) {
                self.notes.update(|v| v.iter_mut().filter(|n| n.how == How::Saving && batch.contains(&n.want)).for_each(|n| n.how = How::Slow));
            }
        });
    }

    fn look_again(self) {
        let store = self.store.get_value();
        spawn_local(async move {
            if !store.again().await {
                return;
            }
            let Some(open) = self.notes.try_get_untracked() else { return };
            let open: Vec<S::C> = open.into_iter().filter(|n| n.how == How::Unknown).map(|n| n.want).collect();
            let Some(v) = untrack(|| store.read()) else { return };
            self.settle(&open);
            for c in open {
                let how = if c.now(&v) == c { How::Saved(untrack(|| store.later(&c))) } else { How::Failed(w().settings.this_wasnt_saved_the_connection.into()) };
                self.mark(&[c], &how);
            }
        });
    }

    fn try_again(self, field: u8) {
        let Some(note) = self.notes.with_untracked(|v| v.iter().find(|n| n.want.field().0 == field).cloned()) else { return };
        if note.how == How::Slow {
            // the one that got no answer is given up
            self.busy.set_value(false);
            self.go();
        } else {
            self.pick(note.want, note.kind);
        }
    }

    fn leave(self) {
        let (waits, sent) = (self.chosen.get_untracked(), self.sent.get_value());
        if waits.is_empty() || waits == sent {
            return;
        }
        let store = self.store.get_value();
        let Some(mut v) = untrack(|| store.read()) else { return };
        for c in &waits {
            c.put(&mut v);
        }
        spawn_local(async move {
            if let Err(e) = store.send(v).await {
                lost(&store, &waits, cut_off(&e));
            }
        });
    }

    /// Beside a control: how saving its choice goes, and the way back.
    pub(super) fn note(self, field: u8) -> impl IntoView {
        self.note_and(field, || None)
    }

    /// The same, with something more to do once it's saved.
    fn note_and(self, field: u8, more: impl Fn() -> Option<AnyView> + Send + Sync + 'static) -> impl IntoView {
        let this = Memo::new(move |_| self.notes.with(|v| v.iter().find(|n| n.want.field().0 == field).cloned()));
        let again = move || view! { <button type="button" class="quiet" on:click=move |_| self.try_again(field)>{w().shared.try_again}</button> };
        move || {
            let n = this.get()?;
            let what = match n.how {
                How::Saving => view! { <span class="hint">{w().settings.saving}</span> }.into_any(),
                How::Slow => view! { <span>{w().settings.no_answer_yet}</span>{again()} }.into_any(),
                How::Unknown => view! { <span>{w().settings.not_known_if_it_was}</span> }.into_any(),
                How::Failed(why) => view! { <span class="field-error">{why}</span>{again()} }.into_any(),
                How::Saved(later) => {
                    let words = match (n.kind, later) {
                        (Kind::Asked, _) => w().retention.saved_older_video_is_being.into(),
                        (Kind::Undo, _) => w().settings.back_as_it_was.into(),
                        (Kind::Choice, Some(who)) => fill(w().settings.saved_gets_it_when_its, &[("who", &who)]),
                        (Kind::Choice, None) => w().settings.saved_2.to_string(),
                    };
                    let undo = n.undo.map(|u| view! { <button type="button" class="quiet" on:click=move |_| self.pick(u.clone(), Kind::Undo)>{w().settings.undo}</button> });
                    view! { <span class="done">{icon::fine()}{words}</span>{undo}{more()} }.into_any()
                }
            };
            Some(view! { <p class="saved">{what}</p> })
        }
    }
}

fn not_kept(store: &impl Store) -> String {
    if store.at_home() { w().settings.save_home_rejected } else { w().settings.this_wasnt_kept_try_again }.into()
}

/// After a yes: what the list read from now on doesn't have; none if no list came. A home computer's
/// list goes through the server and may be a moment behind.
async fn still_missing<S: Store>(store: &S, of: &[S::C]) -> Option<Vec<S::C>> {
    let mut left = None;
    for i in 0..8 {
        util::sleep(i * 300).await;
        if store.again().await
            && let Some(v) = untrack(|| store.read())
        {
            let now: Vec<S::C> = of.iter().filter(|c| c.now(&v) != **c).cloned().collect();
            let done = now.is_empty();
            left = Some(now);
            if done {
                break;
            }
        }
    }
    left
}

/// Not saved, and its page is gone: whichever page shows says so.
fn lost<S: Store>(store: &S, of: &[S::C], maybe: bool) {
    let ctx = store.ctx();
    let (whose, url) = untrack(|| store.whose());
    let fields: Vec<String> = of.iter().map(|c| c.field().1.to_string()).collect();
    let what = fill(w().settings.changed_fields, &[("whose", &whose), ("fields", &and(&fields))]);
    let text = if maybe { fill(w().settings.it_isnt_known_if_this, &[("what", &what)]) } else { fill(w().settings.this_wasnt_saved, &[("what", &what)]) };
    ctx.frame.say(text.clone(), true);
    let mut b = Banner::new(Tone::Info, text, "");
    let shut = move || ctx.frame.banner.set(None);
    b.actions.push((
        w().settings.open,
        Callback::new(move |()| {
            shut();
            let _ = util::window().location().assign(&url);
        }),
    ));
    b.actions.push((w().shared.ok, Callback::new(move |()| shut())));
    ctx.frame.banner.set(Some(b));
}

// ---- a question before what can't be undone

#[derive(Clone)]
struct Asked {
    /// where it stands: its control's field
    at: u8,
    text: String,
    act: &'static str,
    acting: &'static str,
    yes: Callback<()>,
    /// focus goes back there
    from: String,
}

/// The question a page asks now, under its control. Back, Escape and "Keep it" are a no.
#[derive(Clone, Copy)]
pub(super) struct Question {
    layer: Layer,
    asked: RwSignal<Option<Asked>>,
    pub busy: RwSignal<bool>,
    pub err: RwSignal<String>,
    /// what to do once it closed
    then: StoredValue<Option<Callback<()>>>,
}

impl Question {
    pub(super) fn new() -> Self {
        let q = Self { layer: Layer::new(), asked: RwSignal::new(None), busy: RwSignal::new(false), err: RwSignal::new(String::new()), then: StoredValue::new(None) };
        let layer = q.layer.on_close(move || {
            let from = q.asked.try_update(Option::take).flatten().map(|a| a.from);
            q.busy.try_set(false);
            q.err.try_set(String::new());
            if let Some(f) = q.then.try_update_value(Option::take).flatten() {
                f.run(());
            } else if let Some(sel) = from {
                focus_soon(sel);
            }
        });
        Self { layer, ..q }
    }

    /// `act`: the yes, in a word or two, and while it's being done. `yes` ends with [`Self::close`].
    pub(super) fn ask(self, at: u8, text: String, (act, acting): (&'static str, &'static str), from: String, yes: impl Fn() + Send + Sync + 'static) {
        let q = Asked { at, text, act, acting, yes: Callback::new(move |()| yes()), from };
        self.err.set(String::new());
        self.asked.set(Some(q));
        self.layer.open();
    }

    pub(super) fn close(self) {
        self.layer.close();
    }

    /// Close, and only then go on: what follows may go back in the history too.
    pub(super) fn close_then(self, f: impl Fn() + Send + Sync + 'static) {
        if self.layer.is_open_now() {
            self.then.set_value(Some(Callback::new(move |()| f())));
            self.layer.close();
        } else {
            f();
        }
    }

    pub(super) fn is_at(self, at: u8) -> bool {
        self.asked.with(|a| a.as_ref().is_some_and(|a| a.at == at))
    }

    /// The question, where it is asked.
    pub(super) fn view(self, at: u8) -> impl IntoView {
        let here = Memo::new(move |_| self.is_at(at));
        move || {
            let a = here.get().then(|| self.asked.get_untracked()).flatten()?;
            Some(view! {
                <div class="set-ask">
                    <Ask question=a.text keep=w().shared.keep_it act=a.act acting=a.acting busy=self.busy.into() error=self.err on_keep=Callback::new(move |()| self.close()) on_act=a.yes />
                </div>
            })
        }
    }
}

// ---- controls

/// A row's words: what it is, and how it is now.
fn row_words(title: Signal<String>, line: Signal<String>) -> impl IntoView {
    view! { <span class="text"><span class="title">{title}</span><Show when=move || !line.with(String::is_empty)><span class="sub">{line}</span></Show></span> }
}

/// On or off: the whole row turns it.
#[component]
pub(super) fn Switch(
    #[prop(into)] title: Signal<String>,
    #[prop(into)] line: Signal<String>,
    #[prop(into)] on: Signal<bool>,
    #[prop(optional, into)] off: Signal<bool>,
    #[prop(into)] id: String,
    set: Callback<bool>,
) -> impl IntoView {
    let about = format!("{id}-about");
    let described = about.clone();
    view! {
        <button type="button" class="bare srow" role="switch" id=id aria-checked=move || on.get().to_string() aria-label=title aria-describedby=described disabled=off on:click=move |_| set.run(!on.get_untracked())>
            <span class="text" id=about><span class="title" aria-hidden="true">{title}</span><Show when=move || !line.with(String::is_empty)><span class="sub">{line}</span></Show></span>
            <span class="switch" aria-hidden="true"></span>
        </button>
    }
}

/// A row that opens in place (▾): what it is, how it is set now, and its form.
#[component]
pub(super) fn Fold(#[prop(into)] title: Signal<String>, #[prop(into)] line: Signal<String>, open: RwSignal<bool>, #[prop(optional, into)] id: String, children: ChildrenFn) -> impl IntoView {
    let children = StoredValue::new(children);
    let id = StoredValue::new(if id.is_empty() { format!("set-{}", util::random_id(6)) } else { id });
    view! {
        <button type="button" class="bare srow" id=id.get_value() aria-expanded=move || open.get().to_string() on:click=move |_| open.update(|o| *o = !*o)>
            {row_words(title, line)}<span class="chev">{icon::next()}</span>
        </button>
        <Show when=move || open.get()><div class="fold-body" role="group" aria-labelledby=id.get_value()>{children.with_value(|c| c())}</div></Show>
    }
}

/// One of a few, side by side: a tap chooses and saves, the arrow keys do nothing. A stored value that
/// isn't offered stands first as its own choice, "900p (now)", while the page is open.
pub(super) fn choices<T: Clone + PartialEq + Send + Sync + 'static>(
    label: &'static str,
    list: impl Fn() -> Vec<(T, String, &'static str)> + Send + Sync + 'static,
    now: Signal<T>,
    odd: impl Fn(&T) -> String + Send + Sync + 'static,
    off: Signal<bool>,
    set: impl Fn(T) + Copy + Send + Sync + 'static,
) -> impl IntoView {
    let list = Memo::new(move |_| list());
    let other = Memo::new(move |was: Option<&Option<T>>| {
        let n = now.get();
        list.with(|l| (!l.iter().any(|o| o.0 == n)).then_some(n)).or_else(|| was.cloned().flatten().filter(|w| list.with(|l| !l.iter().any(|o| o.0 == *w))))
    });
    let all = move || other.get().map(|v| (odd(&v), v, "", true)).into_iter().chain(list.get().into_iter().map(|(v, w, small)| (w, v, small, false))).collect::<Vec<_>>();
    let id = format!("ch-{}", util::random_id(6));
    let named = id.clone();
    view! {
        <div class="field" role="group" aria-labelledby=named>
            <p class="lab" id=id>{label}</p>
            <div class="seg">
                <For each=all key=|o| (o.0.clone(), o.3) let((word, value, small, own))>
                    {
                        let v = StoredValue::new(value);
                        let on = Memo::new(move |_| v.with_value(|v| now.with(|n| n == v)));
                        let wide = word.chars().count() > 13;
                        view! {
                            <button type="button" class:wide=wide aria-pressed=move || on.get().to_string() disabled=off on:click=move |_| set(v.get_value())>
                                <span>{move || if own && on.get() { fill(w().settings.current_choice, &[("choice", &word)]) } else { word.clone() }}{(!small.is_empty()).then(|| view! { <small>{small}</small> })}</span>
                            </button>
                        }
                    }
                </For>
            </div>
        </div>
    }
}

/// Why nothing can be changed now: once, on top.
pub(super) fn off_line(words: Signal<Option<String>>) -> impl IntoView {
    move || words.get().map(|w| view! { <p class="set-off">{icon::todo()}<span>{w}</span></p> })
}

fn off_for_all(ctx: Ctx) -> Option<String> {
    if ctx.is_read_only() {
        return Some(util::or_in_app(w().settings.your_plan_ended_so_settings, w().settings.this_account_is_paused_so).into());
    }
    (!ctx.connected.get()).then(|| w().settings.not_connected_right_now_you.into())
}

/// Why how a home keeps its videos can't be changed now.
pub(super) fn home_off(ctx: Ctx, home: HomeCtx) -> Option<String> {
    off_for_all(ctx).or_else(|| if home.fixed_from_here(ctx) { Some(w().retention.home_only.into()) } else { computer_offline(ctx, home).map(|_| w().settings.the_home_computer_is_offline_2.into()) })
}

/// The camera records straight to the cloud, past any home computer.
fn is_cloud_camera(ctx: Ctx, home: HomeCtx, id: &str) -> bool {
    home.is_cloud_only(ctx) || home.meta(ctx).is_some_and(|m| m.movable.iter().any(|c| c == id))
}

fn camera_off(ctx: Ctx, home: HomeCtx, id: &str) -> Option<String> {
    if home.camera_fixed_from_here(ctx, id) || !is_cloud_camera(ctx, home, id) { home_off(ctx, home) } else { off_for_all(ctx) }
}

// ---- where videos are kept

/// "at home and in the cloud"
fn places_words(p: StoragePlaces, has_cloud: bool, heading: bool) -> String {
    let mut places = Vec::new();
    for (on, title, inline) in [
        (p.home, w().retention.at_home_2, w().retention.at_home),
        (p.cloud && has_cloud, w().retention.in_the_cloud_2, w().retention.in_the_cloud),
        (p.camera, w().retention.on_the_camera, w().retention.on_camera_inline),
    ] {
        if on {
            places.push(if heading && places.is_empty() { title } else { inline }.into());
        }
    }
    if places.is_empty() { if heading { w().retention.nowhere } else { w().retention.nowhere_inline }.into() } else { and(&places) }
}

/// What the cloud keeps at most, in days: the plan's.
pub(super) fn cloud_cap(ctx: Ctx) -> Option<u32> {
    (!ctx.lan.get()).then(|| ctx.account.with(|a| a.retention_days)).filter(|d| *d > 0)
}

/// Before changing where videos are kept: what is deleted, and what the yes is called.
fn places_question(ctx: Ctx, was: StoragePlaces, to: StoragePlaces, has_cloud: bool, camera: Option<&str>) -> Option<(String, (&'static str, &'static str))> {
    if was.cloud && !to.cloud && has_cloud {
        let text = camera.map_or_else(|| w().retention.delete_cloud.to_string(), |name| fill(w().camera_settings.delete_camera_cloud, &[("name", &name)]));
        let next = if to.home {
            Some(w().retention.new_video_home)
        } else if to.camera {
            Some(w().retention.new_video_camera)
        } else {
            None
        };
        let text = next.map_or_else(|| text.clone(), |next| fill(w().shared.sentences, &[("first", &text), ("last", &next)]));
        return Some((text, (w().retention.delete_and_save, w().settings.saving)));
    }
    // the home computer lets go only of what the cloud has
    (was.home && !to.home && to.cloud && has_cloud).then(|| {
        let text = cloud_cap(ctx).map_or_else(
            || w().retention.drop_home_copies.into(),
            |n| {
                let template = if crate::locales::lang().one(i64::from(n)) { w().retention.drop_home_copies_one } else { w().retention.drop_home_copies_other };
                fill(template, &[("n", &n)])
            },
        );
        (text, (w().camera_settings.turn_off, w().settings.saving))
    })
}

// ---- how long a home keeps its videos

/// Camera, home, cloud: whether each keeps video.
const fn places_on(p: StoragePlaces) -> [bool; 3] {
    [p.camera, p.home, p.cloud]
}

/// Camera, home, cloud: how many days each keeps; 0 as long as it can.
const fn days_of(k: &Retention) -> [u32; 3] {
    [k.camera_days, k.home_days, k.cloud_days]
}

/// One thing about where and how long a home keeps video.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) enum RetentionSet {
    /// camera 0, home 1, cloud 2
    Place(usize, bool),
    Days(usize, u32),
    Gb(u32),
}

impl Change for RetentionSet {
    type Of = Retention;

    fn put(&self, k: &mut Retention) {
        match *self {
            Self::Place(i, on) => *[&mut k.places.camera, &mut k.places.home, &mut k.places.cloud][i] = on,
            Self::Days(i, d) => *[&mut k.camera_days, &mut k.home_days, &mut k.cloud_days][i] = d,
            Self::Gb(g) => k.camera_gb = g,
        }
    }

    fn now(&self, k: &Retention) -> Self {
        match *self {
            Self::Place(i, _) => Self::Place(i, places_on(k.places)[i]),
            Self::Days(i, _) => Self::Days(i, days_of(k)[i]),
            Self::Gb(_) => Self::Gb(k.camera_gb),
        }
    }

    fn field(&self) -> (u8, &'static str) {
        match *self {
            Self::Place(i, _) => (30 + i as u8, w().retention.where_videos_are_kept),
            Self::Days(i, _) => (33 + i as u8, w().retention.how_long_videos_are_kept),
            Self::Gb(_) => (36, w().retention.space_on_each_camera),
        }
    }
}

#[derive(Clone)]
pub(super) struct HomeStore {
    ctx: Ctx,
    home: HomeCtx,
}

impl Store for HomeStore {
    type C = RetentionSet;

    fn ctx(&self) -> Ctx {
        self.ctx
    }

    fn read(&self) -> Option<Retention> {
        let id = self.home.info.with_untracked(|s| s.id.clone());
        self.ctx.homes.with(|v| v.iter().find(|s| s.id == id).map(|s| s.retention))
    }

    async fn send(&self, retention: Retention) -> Res<()> {
        let c = self.ctx.client.get_untracked().ok_or("disconnected")?;
        c.act(Action::SetRetention { home_id: self.home.info.with_untracked(|s| s.id.clone()), retention }).await
    }

    fn whose(&self) -> (String, String) {
        (self.home.info.with_untracked(|s| s.name.clone()), util::settings_url().to_string())
    }

    fn at_home(&self) -> bool {
        !self.home.is_cloud_only(self.ctx)
    }
}

/// "30 days", "until space runs low"
fn days_words(d: u32, cloud: bool, heading: bool) -> String {
    if d == 0 {
        return match (cloud, heading) {
            (true, true) => w().retention.as_long_heading,
            (true, false) => w().retention.as_long_as_possible,
            (false, true) => w().retention.space_low_heading,
            (false, false) => w().retention.until_space_runs_low,
        }
        .into();
    }
    let template = if crate::locales::lang().one(i64::from(d)) { w().retention.days_one } else { w().retention.days_other };
    fill(template, &[("n", &d)])
}

/// How long a home keeps its videos, and where (owner): a row that opens in place. Each choice saves
/// itself; one that deletes video asks first.
#[component]
#[allow(clippy::too_many_lines, reason = "three places, each with its days and its question")]
pub(super) fn VideoKept(home: HomeCtx) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let s = Saver::new(HomeStore { ctx, home });
    let q = Question::new();
    let open = RwSignal::new(false);
    let why = Memo::new(move |_| home_off(ctx, home));
    let off = Signal::derive(move || why.with(Option::is_some));
    let has_cloud = Memo::new(move |_| home.info.with(|s| s.cloud));
    let cloud_only = Memo::new(move |_| home.is_cloud_only(ctx));
    let keep = s.get(|k| *k);
    // camera 0, home 1, cloud 2: offered here
    let offered = move |i: usize| match i {
        0 | 1 => !cloud_only.get(),
        _ => has_cloud.get(),
    };
    let names = [w().retention.on_each_camera_2, w().retention.at_home_2, w().retention.in_the_cloud_2];
    let line = Signal::derive(move || {
        let k = keep.get();
        let (days, on) = (days_of(&k), places_on(k.places));
        let parts: Vec<String> = (0..3)
            .filter(|&i| on[i] && offered(i))
            .map(|i| {
                if i == 0 {
                    fill(w().camera_settings.camera_max, &[("label", &(names[0])), ("size", &k.camera_gb)])
                } else {
                    fill(w().retention.storage_duration, &[("name", &(names[i])), ("duration", &days_words(days[i], i == 2, false))])
                }
            })
            .collect();
        if parts.is_empty() { w().retention.nowhere.into() } else { parts.join(" · ") }
    });
    // cameras that record straight to the cloud, past the home computer
    let only_in_cloud = move || -> Vec<String> {
        let movable = home.meta(ctx).map_or_default(|m| m.movable);
        home.info.with_untracked(|s| s.cameras.iter().filter(|c| movable.contains(&c.id) || home.is_cloud_only(ctx)).map(|c| c.name.clone()).collect())
    };
    let days = move |i: usize| -> AnyView {
        if i == 0 {
            let list = || [4, 8, 16, 32].iter().map(|g| (*g, fill(w().retention.size_gb, &[("g", &g)]), "")).collect::<Vec<_>>();
            return view! {
                <div class="indent">{choices(w().retention.at_most_on_each_camera, list, s.get(|k| k.camera_gb), |g| fill(w().retention.size_gb, &[("g", &g)]), off, move |g| s.choose(RetentionSet::Gb(g)))}</div>
                {s.note(36)}
            }
            .into_any();
        }
        let cloud = i == 2;
        let list = move || {
            let most = if cloud { cloud_cap(ctx) } else { None };
            let mut v: Vec<(u32, String, &'static str)> = [7, 30, 90].into_iter().filter(|d| most.is_none_or(|c| *d < c)).map(|d| (d, fill(w().retention.days, &[("d", &d)]), "")).collect();
            match most {
                Some(c) => v.push((c, fill(w().retention.as_long_as_possible_days, &[("c", &c)]), "")),
                None => v.push((0, days_words(0, cloud, true), "")),
            }
            v
        };
        // the cloud keeps "as long as possible" for as long as the plan does
        let now = s.get(move |k| match days_of(k)[i] {
            0 if cloud => untrack(|| cloud_cap(ctx)).unwrap_or(0),
            d => d,
        });
        let set = move |d: u32| {
            let was = now.get_untracked();
            // the plan's most is kept as "as long as possible": it follows the plan
            let most = if cloud { untrack(|| cloud_cap(ctx)) } else { None };
            let (d, days) = if most == Some(d) { (0, d) } else { (d, d) };
            let c = RetentionSet::Days(i, d);
            if days > 0 && (was == 0 || days < was) {
                let text = fill(if cloud { w().retention.age_cloud } else { w().retention.age_home }, &[("age", &days_words(days, cloud, false))]);
                q.ask(33 + i as u8, text, (w().retention.delete_and_save, w().settings.saving), format!("#keep-place-{i}"), move || {
                    s.choose_asked(c.clone());
                    q.close();
                });
            } else {
                s.choose(c);
            }
        };
        view! {
            <div class="indent">{choices(w().retention.for_, list, now, move |d| days_words(*d, cloud, true), off, set)}</div>
            {q.view(33 + i as u8)}
            {s.note(33 + i as u8)}
        }
        .into_any()
    };
    let place = move |i: usize| {
        let on = Signal::derive(move || keep.with(|k| places_on(k.places)[i]));
        let last = Memo::new(move |_| on.get() && keep.with(|k| (0..3).filter(|&j| places_on(k.places)[j] && offered(j)).count() == 1));
        let line = Signal::derive(move || if last.get() { w().retention.videos_have_to_be_kept.to_string() } else { String::new() });
        let id = format!("keep-place-{i}");
        let sel = StoredValue::new(format!("#{id}"));
        let set = Callback::new(move |to: bool| {
            let c = RetentionSet::Place(i, to);
            let was = untrack(|| keep.get().places);
            let mut next = was;
            *[&mut next.camera, &mut next.home, &mut next.cloud][i] = to;
            let mut ask = if i == 1 && !to && !next.cloud {
                Some((w().retention.this_deletes_all_video_kept.into(), (w().retention.delete_and_save, w().settings.saving)))
            } else {
                untrack(|| places_question(ctx, was, next, has_cloud.get(), None))
            };
            if let Some((text, _)) = ask.as_mut().filter(|_| i == 2 && !to) {
                let gone = untrack(only_in_cloud);
                if !gone.is_empty() && !cloud_only.get_untracked() {
                    let template = if crate::locales::lang().one(gone.len() as i64) { w().retention.cloud_only_one } else { w().retention.cloud_only_other };
                    text.push_str(&fill(template, &[("who", &and(&gone))]));
                }
            }
            match ask {
                Some((text, act)) => q.ask(30 + i as u8, text, act, sel.get_value(), move || {
                    s.choose_asked(c.clone());
                    q.close();
                }),
                None => s.choose(c),
            }
        });
        view! {
            <Show when=move || offered(i)>
                <Switch id=id.clone() title=Signal::stored(names[i].to_string()) line=line on=on off=Signal::derive(move || off.get() || last.get()) set=set />
                {q.view(30 + i as u8)}
                {s.note(30 + i as u8)}
                <Show when=move || on.get()>{days(i)}</Show>
            </Show>
        }
    };
    view! {
        <Fold title=Signal::stored(w().retention.how_long_theyre_kept.to_string()) line=line open=open id=format!("keep-{}", home.info.with_untracked(|s| s.id.clone()))>
            {off_line(why.into())}
            {place(1)}
            {place(2)}
            {place(0)}
            <p class="hint">{w().retention.when_space_runs_low_the}</p>
        </Fold>
    }
}

// ---- a camera

/// One thing about a camera.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) enum CameraSet {
    Name(String),
    Height(u32),
    Fps(u32),
    Before(u32),
    After(u32),
    Between(Between),
    /// its own places; none: as the home
    Own(Option<StoragePlaces>),
    Away(bool),
    Orientation(Option<Orientation>),
    Voice(Option<u8>),
    Look(bool),
}

impl Change for CameraSet {
    type Of = (String, CameraSettings);

    fn put(&self, (name, s): &mut Self::Of) {
        match self {
            Self::Name(v) => name.clone_from(v),
            Self::Height(v) => s.max_height = *v,
            Self::Fps(v) => s.fps = *v,
            Self::Before(v) => s.pre_roll_s = *v,
            Self::After(v) => s.post_roll_s = *v,
            Self::Between(v) => s.between = *v,
            Self::Own(v) => s.places = *v,
            Self::Away(v) => s.retired = *v,
            Self::Orientation(v) => s.orientation = *v,
            Self::Voice(v) => s.voice = *v,
            Self::Look(v) => s.recognise = *v,
        }
    }

    fn now(&self, (name, s): &Self::Of) -> Self {
        match self {
            Self::Name(_) => Self::Name(name.clone()),
            Self::Height(_) => Self::Height(s.max_height),
            Self::Fps(_) => Self::Fps(s.fps),
            Self::Before(_) => Self::Before(s.pre_roll_s),
            Self::After(_) => Self::After(s.post_roll_s),
            Self::Between(_) => Self::Between(s.between),
            Self::Own(_) => Self::Own(s.places),
            Self::Away(_) => Self::Away(s.retired),
            Self::Orientation(_) => Self::Orientation(s.orientation),
            Self::Voice(_) => Self::Voice(s.voice),
            Self::Look(_) => Self::Look(s.recognise),
        }
    }

    fn field(&self) -> (u8, &'static str) {
        match self {
            Self::Name(_) => (NAME, "name"),
            Self::Height(_) => (QUALITY, "quality"),
            Self::Fps(_) => (2, w().camera_settings.pictures_a_second),
            Self::Before(_) => (3, w().camera_settings.start_before),
            Self::After(_) => (4, w().camera_settings.go_on_after),
            Self::Between(_) => (5, w().camera_settings.pictures_between_videos),
            Self::Own(_) => (WHERE, w().retention.where_videos_are_kept),
            Self::Away(_) => (7, w().camera_settings.put_away),
            Self::Orientation(_) => (8, w().camera_settings.how_the_picture_is_turned),
            Self::Voice(_) => (9, w().camera_settings.your_voice_there),
            Self::Look(_) => (LOOK, w().camera_settings.say_what_moves),
        }
    }
}

const NAME: u8 = 0;
const QUALITY: u8 = 1;
const WHERE: u8 = 6;
const LOOK: u8 = 10;
/// the question whether to remove it
const REMOVE: u8 = 20;

#[derive(Clone)]
pub(super) struct CameraStore {
    ctx: Ctx,
    home: HomeCtx,
    home_id: String,
    id: String,
}

impl CameraStore {
    fn camera<T>(&self, f: impl FnOnce(&Camera) -> T) -> Option<T> {
        self.ctx.homes.with(|v| v.iter().find(|s| s.id == self.home_id)?.cameras.iter().find(|c| c.id == self.id).map(f))
    }
}

impl Store for CameraStore {
    type C = CameraSet;

    fn ctx(&self) -> Ctx {
        self.ctx
    }

    fn read(&self) -> Option<(String, CameraSettings)> {
        self.camera(|c| (c.name.clone(), c.settings))
    }

    async fn send(&self, (name, settings): (String, CameraSettings)) -> Res<()> {
        let c = self.ctx.client.get_untracked().ok_or("disconnected")?;
        c.act(Action::SetCamera { camera: camera_ref(&c, &self.home_id, &self.id), name, settings }).await
    }

    fn whose(&self) -> (String, String) {
        (self.camera(|c| c.name.clone()).unwrap_or_default(), format!("{}#camera={}", util::settings_url(), self.id))
    }

    fn at_home(&self) -> bool {
        !is_cloud_camera(self.ctx, self.home, &self.id)
    }

    fn later(&self, c: &CameraSet) -> Option<String> {
        // the rest is the home's, not the camera's
        let its = !matches!(c, CameraSet::Name(_) | CameraSet::Own(_) | CameraSet::Away(_) | CameraSet::Look(_));
        self.camera(|c| (!c.online).then(|| c.name.clone())).flatten().filter(|_| its)
    }
}

/// "Use for all 5 cameras": the same choice for the home's other cameras, and back again.
#[derive(Clone, PartialEq)]
enum All {
    Idle,
    Doing,
    /// how many have it, and who didn't answer
    Done(usize, Vec<String>),
    Undone,
}

#[derive(Clone, Copy)]
struct ForAll {
    f: Form,
    how: RwSignal<All>,
    /// what each had: its id, and the choice
    before: StoredValue<Vec<(String, CameraSet)>>,
}

impl ForAll {
    fn new(f: Form) -> Self {
        Self { f, how: RwSignal::new(All::Idle), before: StoredValue::new(vec![]) }
    }

    /// The home's cameras in use that can have `c`, this one too: (id, name, has it already).
    fn cameras(self, c: &CameraSet) -> Vec<(String, String, bool)> {
        let Form { ctx, home, .. } = self.f;
        home.info.with(|s| {
            s.cameras
                .iter()
                .filter(|x| !x.pending && !x.settings.retired && !home.camera_fixed_from_here(ctx, &x.id))
                .filter(|x| *c != CameraSet::Look(true) || x.recognises || x.settings.recognise)
                .map(|x| (x.id.clone(), x.name.clone(), c.now(&(x.name.clone(), x.settings)) == *c))
                .collect()
        })
    }

    fn store(self, id: &str) -> CameraStore {
        let Form { ctx, home, .. } = self.f;
        CameraStore { ctx, home, home_id: home.info.with_untracked(|s| s.id.clone()), id: id.to_string() }
    }

    /// Each its own change; who didn't get it. All at once: they are different cameras.
    async fn send(stores: Vec<(CameraStore, CameraSet)>) -> Vec<String> {
        let one = async |(s, c): (CameraStore, CameraSet)| {
            let mut v = untrack(|| s.read())?;
            let name = v.0.clone();
            c.put(&mut v);
            let done = match select(pin!(s.send(v)), pin!(util::sleep(15_000))).await {
                Either::Left((r, _)) => r.is_ok(),
                Either::Right(_) => false,
            };
            (!done || still_missing(&s, &[c]).await.is_none_or(|m| !m.is_empty())).then_some(name)
        };
        join_all(stores.into_iter().map(one)).await.into_iter().flatten().collect()
    }

    fn give(self, c: &CameraSet) {
        let cameras = untrack(|| self.cameras(c));
        let others: Vec<_> = cameras.iter().filter(|x| !x.2).map(|x| (self.store(&x.0), c.clone())).collect();
        // tried again: what they had at first stays
        self.before.update_value(|b| {
            for (s, c) in &others {
                if let Some(v) = untrack(|| s.read()).filter(|_| !b.iter().any(|x| x.0 == s.id)) {
                    b.push((s.id.clone(), c.now(&v)));
                }
            }
        });
        self.how.set(All::Doing);
        spawn_local(async move {
            let missing = Self::send(others).await;
            self.f.ctx.frame.say(if missing.is_empty() { w().settings.saved_for_all } else { w().settings.not_saved_for_all }, !missing.is_empty());
            self.how.try_set(All::Done(cameras.len() - missing.len(), missing));
        });
    }

    fn undo(self, own: Option<CameraSet>) {
        let back = self.before.try_update_value(std::mem::take).unwrap_or_default();
        let back = back.into_iter().map(|(id, c)| (self.store(&id), c)).collect();
        if let Some(c) = own {
            self.f.s.pick(c, Kind::Undo);
        }
        self.how.set(All::Doing);
        spawn_local(async move {
            let missing = Self::send(back).await;
            self.how.try_set(if missing.is_empty() { All::Undone } else { All::Done(0, missing) });
        });
    }

    /// Under a choice: how it was saved, here and for all.
    fn note(self, field: u8) -> impl IntoView {
        let s = self.f.s;
        let mine = move || s.notes.with(|v| v.iter().find(|n| n.want.field().0 == field).cloned());
        // another choice begins anew
        let want = Memo::new(move |_| mine().filter(|n| n.kind != Kind::Undo).map(|n| n.want));
        Effect::new(move |was: Option<()>| {
            if want.get().is_some() && was.is_some() {
                self.how.set(All::Idle);
                self.before.set_value(vec![]);
            }
        });
        let offer = move || {
            let c = want.get()?;
            let cameras = self.cameras(&c);
            let n = cameras.len();
            (n > 1 && cameras.iter().any(|c| !c.2)).then(|| {
                let words = if n == 2 { w().settings.use_for_both_cameras.into() } else { fill(w().settings.use_for_all_cameras, &[("n", &n)]) };
                view! { <button type="button" class="quiet" on:click=move |_| self.give(&c)>{words}</button> }.into_any()
            })
        };
        let all = move || match self.how.get() {
            All::Idle => None,
            All::Doing => Some(view! { <p class="saved"><span class="hint">{w().settings.saving_for_all}</span></p> }.into_any()),
            All::Undone => Some(view! { <p class="saved"><span class="done">{icon::fine()}{w().settings.back_as_they_were}</span></p> }.into_any()),
            All::Done(n, missing) => {
                let own = untrack(mine);
                let (again, undo) = (own.as_ref().map(|n| n.want.clone()), own.and_then(|n| n.undo));
                let words = if missing.is_empty() {
                    view! { <span class="done">{icon::fine()}{fill(w().settings.saved_for_all_cameras, &[("n", &n)])}</span> }.into_any()
                } else {
                    view! { <span class="field-error">{fill(w().settings.done_on_no_answer, &[("n", &n), ("value", &and(&missing))])}</span> }.into_any()
                };
                Some(
                    view! {
                        <p class="saved">
                            {words}
                            {(!missing.is_empty() && n > 0).then_some(again).flatten().map(|c| view! { <button type="button" class="quiet" on:click=move |_| self.give(&c)>{w().shared.try_again}</button> })}
                            {(n > 0).then(|| view! { <button type="button" class="quiet" on:click=move |_| self.undo(undo.clone())>{w().settings.undo}</button> })}
                        </p>
                    }
                    .into_any(),
                )
            }
        };
        view! {
            <Show when=move || self.how.with(|h| *h == All::Idle) fallback=all>{s.note_and(field, offer)}</Show>
        }
    }
}

/// A camera's settings, shared by the page's parts.
#[derive(Clone, Copy)]
struct Form {
    ctx: Ctx,
    home: HomeCtx,
    id: StoredValue<String>,
    camera: Memo<Option<Camera>>,
    name: Memo<String>,
    s: Saver<CameraStore>,
    q: Question,
    /// why nothing can be changed now
    why: Signal<Option<String>>,
    off: Signal<bool>,
}

/// A camera's settings (owner): a screen of its own. `back_to`: where Back goes, if not to the camera.
#[component]
pub(super) fn CameraSettingsPage(
    home: HomeCtx,
    camera: Memo<Option<Camera>>,
    name: Memo<String>,
    back: Callback<()>,
    #[prop(optional)] back_to: Option<&'static str>,
    gone: Callback<Gone>,
) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let id = camera.with_untracked(|c| c.as_ref().map(|c| c.id.clone())).unwrap_or_default();
    let store = CameraStore { ctx, home, home_id: home.info.with_untracked(|s| s.id.clone()), id: id.clone() };
    let why = {
        let id = id.clone();
        Memo::new(move |_| camera_off(ctx, home, &id))
    };
    let f = Form { ctx, home, id: StoredValue::new(id), camera, name, s: Saver::new(store), q: Question::new(), why: why.into(), off: Signal::derive(move || why.with(Option::is_some)) };
    focus_soon("#cs-title");
    util::window().scroll_to_with_x_and_y(0.0, 0.0);
    let label = Signal::derive(move || back_to.map_or_else(|| name.get(), Into::into));
    let title = Signal::derive(move || fill(w().settings.settings, &[("name", &name.get())]));
    let under = Signal::derive(move || if ctx.homes.with(|v| v.len() > 1) { home.info.with(|s| s.name.clone()) } else { String::new() });
    let own_places = move || !f.id.with_value(|id| is_cloud_camera(ctx, home, id));
    let talks = move || !util::in_app() && (camera.with(|c| c.as_ref().is_some_and(|c| c.talks)) || f.s.stored.with(|v| v.1.voice.is_some()));
    view! {
        <section class="set-page camera-settings">
            <Header back=(label, back) title=title id="cs-title" under=under />
            {off_line(f.why)}
            <NameField f=f />
            {quality(f)}
            <ul class="set-list">
                {looks(f)}
                <li>{turned(f)}</li>
                <Show when=talks><li>{voice(f)}</li></Show>
            </ul>
            <Show when=own_places>
                <h2>{w().retention.its_videos}</h2>
                <ul class="set-list">
                    <li>{own_place(f)}</li>
                </ul>
            </Show>
            <ul class="set-list apart">
                <li>{more(f)}</li>
                <WifiSetting camera=camera />
                <PlaceSetting home=home camera=camera moved=gone off=f.off />
                <li>{put_away(f)}</li>
                <li>{remove(f, gone)}</li>
            </ul>
        </section>
    }
}

/// Its picture and its name, which saves on Done, on leaving the field, and on leaving the page.
#[component]
fn NameField(f: Form) -> impl IntoView {
    let s = f.s;
    let stored = s.get(|v| v.0.clone());
    let typed = RwSignal::new(None::<String>);
    let save = move || {
        // empty: the old one returns
        if let Some(t) = typed.try_update(Option::take).flatten().map(|t| t.trim().to_string()).filter(|t| !t.is_empty()) {
            s.choose(CameraSet::Name(t));
        }
    };
    // leaving the page: the saver's own leaving ran already, so what was typed goes at once
    on_cleanup(move || {
        save();
        s.leave();
    });
    // the tab closes: no time to leave the field
    let hide = window_event_listener(leptos::ev::pagehide, move |_| save());
    on_cleanup(move || hide.remove());
    let done = move |e: leptos::ev::KeyboardEvent| {
        if e.key() == "Enter" {
            e.prevent_default();
            save();
            focus_soon("#cs-title");
        }
    };
    let pic = move || f.ctx.pics.latest.with(|m| f.id.with_value(|id| m.get(id).map(|p| p.0.clone())));
    view! {
        <div class="cs-top">
            <span class="pic" aria-hidden="true">{move || pic().map(|u| view! { <img src=u alt="" /> })}</span>
            <div class="field">
                <label for="cs-name">{w().camera_settings.name}</label>
                <input id="cs-name" type="text" maxlength="60" enterkeyhint="done" autocomplete="off" disabled=f.off prop:value=move || typed.get().unwrap_or_else(|| stored.get())
                    on:input=move |e| typed.set(Some(event_target_value(&e))) on:blur=move |_| save() on:keydown=done />
            </div>
        </div>
        {s.note(NAME)}
    }
}

fn quality(f: Form) -> impl IntoView {
    let all = ForAll::new(f);
    let list = || vec![(480, w().camera_settings.low.into(), "480p"), (720, w().camera_settings.medium.into(), "720p"), (1080, w().camera_settings.high.into(), "1080p")];
    view! {
        <div id="cs-quality">{choices(w().camera_settings.quality, list, f.s.get(|v| v.1.max_height), |h| fill(w().camera_settings.resolution, &[("n", h)]), f.off, move |h| f.s.choose(CameraSet::Height(h)))}</div>
        {all.note(QUALITY)}
    }
}

/// Say what moves: where its home computer can.
fn looks(f: Form) -> impl IntoView {
    let all = ForAll::new(f);
    let can = Memo::new(move |_| f.camera.with(|c| c.as_ref().is_some_and(|c| c.recognises)) || f.s.now().1.recognise || f.s.stored.with(|v| v.1.recognise));
    view! {
        <Show when=move || can.get()>
            <li>
                <Switch id="cs-look" title=Signal::stored(w().camera_settings.say_what_moves_2.to_string()) line=Signal::stored(w().camera_settings.a_person_a_pet_a.to_string())
                    on=f.s.get(|v| v.1.recognise) off=f.off set=Callback::new(move |on| f.s.choose(CameraSet::Look(on))) />
                {all.note(LOOK)}
            </li>
        </Show>
    }
}

fn orientation() -> [(Option<Orientation>, &'static str); 5] {
    [
        (None, w().camera_settings.turns_with_the_camera),
        (Some(Orientation::Up), w().camera_settings.fixed_standing_up),
        (Some(Orientation::Left), w().camera_settings.fixed_on_its_left_side),
        (Some(Orientation::Right), w().camera_settings.fixed_on_its_right_side),
        (Some(Orientation::Down), w().camera_settings.fixed_upside_down),
    ]
}

fn turned(f: Form) -> impl IntoView {
    let open = RwSignal::new(false);
    let now = f.s.get(|v| v.1.orientation);
    let words = |s: Option<Orientation>| orientation().iter().find(|x| x.0 == s).map_or_default(|x| x.1.to_string());
    view! {
        <Fold title=Signal::stored(w().camera_settings.if_the_picture_is_turned.to_string()) line=Signal::derive(move || words(now.get())) open=open>
            <p class="hint">{w().camera_settings.fix_it_if_the_video}</p>
            {choices(w().camera_settings.the_picture, || orientation().iter().map(|(s, w)| (*s, (*w).to_string(), "")).collect(), now, |_| String::new(), f.off, move |s| f.s.choose(CameraSet::Orientation(s)))}
        </Fold>
        {f.s.note(8)}
    }
}

/// Its own places, or the home's.
fn own_place(f: Form) -> impl IntoView {
    let Form { ctx, home, s, q, .. } = f;
    let open = RwSignal::new(false);
    let has_cloud = move || home.info.with(|s| s.cloud);
    let homes = move || home.info.with(|s| s.retention.places);
    let own = s.get(|v| v.1.places);
    let words = move |p: StoragePlaces, heading| places_words(p, has_cloud(), heading);
    let line = Signal::derive(move || own.get().map_or_else(|| fill(w().retention.as_the_home, &[("value", &words(homes(), false))]), |p| words(p, true)));
    // from what it has now to that; asking first where video goes
    let go = move |to: Option<StoragePlaces>, from: String| {
        let (was, next) = untrack(|| (own.get().unwrap_or_else(homes), to.unwrap_or_else(homes)));
        let name = f.name.get_untracked();
        match untrack(|| places_question(ctx, was, next, has_cloud(), Some(name.as_str()))) {
            Some((text, act)) => q.ask(WHERE, text, act, from, move || {
                s.choose_asked(CameraSet::Own(to));
                q.close();
            }),
            None => s.choose(CameraSet::Own(to)),
        }
    };
    let pick = move |its: bool| go(its.then(|| untrack(homes)), "#cs-where".into());
    let place = move |i: usize, title: &'static str| {
        let on = Signal::derive(move || own.get().is_some_and(|p| [p.camera, p.home, p.cloud][i]));
        // the last one stays: videos have to be kept somewhere
        let last = Memo::new(move |_| on.get() && own.get().is_some_and(|p| u8::from(p.camera) + u8::from(p.home) + u8::from(p.cloud && has_cloud()) == 1));
        let line = Signal::derive(move || if last.get() { w().retention.videos_have_to_be_kept.to_string() } else { String::new() });
        let id = format!("cs-place-{i}");
        let sel = StoredValue::new(format!("#{id}"));
        let set = Callback::new(move |to: bool| {
            let Some(mut p) = own.get_untracked() else { return };
            *[&mut p.camera, &mut p.home, &mut p.cloud][i] = to;
            go(Some(p), sel.get_value());
        });
        view! { <Switch id=id title=Signal::stored(title.to_string()) line=line on=on off=Signal::derive(move || f.off.get() || last.get()) set=set /> }
    };
    view! {
        <Fold id="cs-where" title=Signal::stored(w().retention.where_theyre_kept.to_string()) line=line open=open>
            {choices(w().retention.this_cameras_videos, || vec![(false, w().retention.as_the_home_2.into(), ""), (true, w().retention.its_own.into(), "")], Signal::derive(move || own.get().is_some()), |_| String::new(), f.off, pick)}
            <Show when=move || own.get().is_some()>
                {place(1, w().retention.at_home_2)}
                <Show when=has_cloud>{place(2, w().retention.in_the_cloud_2)}</Show>
                {place(0, w().retention.on_the_camera)}
            </Show>
            {q.view(WHERE)}
            <p class="hint">{w().retention.for_how_long_is_the}</p>
        </Fold>
        {s.note(WHERE)}
    }
}

fn voice(f: Form) -> impl IntoView {
    let open = RwSignal::new(false);
    let now = f.s.get(|v| v.1.voice);
    let line = Signal::derive(move || match now.get().unwrap_or(protocol::voice::VOLUME) {
        40 => w().camera_settings.quiet.to_string(),
        protocol::voice::VOLUME => w().camera_settings.normal.into(),
        100 => w().camera_settings.loud.into(),
        n => fill(w().camera_settings.volume_percent, &[("n", &n)]),
    });
    view! {
        <Fold title=Signal::stored(w().camera_settings.your_voice_there_2.to_string()) line=line open=open>
            <fieldset class="voice" disabled=f.off>
                <VoiceFields home_id=Signal::derive(move || f.home.info.with(|s| s.id.clone())) id=f.id.get_value() volume=now set=Callback::new(move |v| f.s.choose(CameraSet::Voice(Some(v)))) />
            </fieldset>
        </Fold>
        {f.s.note(9)}
    }
}

/// "10 s", "1 min"
fn secs(s: u32) -> String {
    if s >= 60 && s.is_multiple_of(60) { fill(w().retention.min, &[("value", &(s / 60))]) } else { fill(w().camera_settings.s, &[("s", &s)]) }
}

fn more(f: Form) -> impl IntoView {
    let open = RwSignal::new(false);
    let s = f.s;
    let list = |v: &'static [u32], word: fn(u32) -> String| move || v.iter().map(|n| (*n, word(*n), "")).collect::<Vec<_>>();
    let every = || [10, 60, 300].iter().map(|n| (Between::Pictures { every_s: *n }, secs(*n), "")).chain([(Between::Nothing, w().retention.none.to_string(), "")]).collect::<Vec<_>>();
    let odd = |b: &Between| match b {
        Between::Pictures { every_s } => secs(*every_s),
        Between::Nothing => w().retention.none.into(),
        Between::Video { .. } => w().camera_settings.low_quality_video.into(),
    };
    view! {
        <Fold title=Signal::stored(w().camera_settings.more.to_string()) line=Signal::stored(w().camera_settings.pictures_a_second_seconds_before.to_string()) open=open>
            {choices(w().camera_settings.pictures_a_second_2, list(&[5, 10, 15, 30], |n| n.to_string()), s.get(|v| v.1.fps), ToString::to_string, f.off, move |n| s.choose(CameraSet::Fps(n)))}
            <p class="hint">{w().retention.fewer_use_less_space_and}</p>
            {s.note(2)}
            {choices(w().camera_settings.a_video_starts_this_long, list(&[0, 5, 10, 20, 30], secs), s.get(|v| v.1.pre_roll_s), |n| secs(*n), f.off, move |n| s.choose(CameraSet::Before(n)))}
            {s.note(3)}
            {choices(w().camera_settings.and_goes_on_this_long, list(&[5, 10, 20, 30], secs), s.get(|v| v.1.post_roll_s), |n| secs(*n), f.off, move |n| s.choose(CameraSet::After(n)))}
            {s.note(4)}
            {choices(w().camera_settings.between_videos_a_picture_every, every, s.get(|v| v.1.between), odd, f.off, move |b| s.choose(CameraSet::Between(b)))}
            {s.note(5)}
        </Fold>
    }
}

fn put_away(f: Form) -> impl IntoView {
    view! {
        <Switch id="cs-away" title=Signal::stored(w().camera_settings.put_away_2.to_string()) line=Signal::stored(w().retention.keeps_its_videos_and_isnt.to_string())
            on=f.s.get(|v| v.1.retired) off=f.off set=Callback::new(move |on| f.s.choose(CameraSet::Away(on))) />
        {f.s.note(7)}
    }
}

fn remove(f: Form, gone: Callback<Gone>) -> impl IntoView {
    let Form { ctx, q, .. } = f;
    let act = move || {
        let Some(c) = ctx.client.get_untracked() else { return q.err.set(why("disconnected")) };
        let (home_id, id, name) = (f.home.info.with_untracked(|s| s.id.clone()), f.id.get_value(), f.name.get_untracked());
        q.busy.set(true);
        q.err.set(String::new());
        spawn_local(async move {
            match c.act(Action::RemoveCamera { camera: camera_ref(&c, &home_id, &id) }).await {
                Ok(()) => q.close_then(move || gone.run(Gone::Removed(name.clone()))),
                Err(e) => {
                    q.busy.try_set(false);
                    q.err.try_set(why(&e));
                }
            }
        });
    };
    let ask = move |_| {
        let template = if f.s.stored.with_untracked(|v| v.1.retired) { w().camera_settings.remove_camera } else { w().camera_settings.remove_camera_keep };
        let text = fill(template, &[("name", &f.name.get_untracked())]);
        q.ask(REMOVE, text, (w().camera_settings.remove, w().camera_settings.removing), "#cs-remove".into(), act);
    };
    view! {
        <Show when=move || !q.is_at(REMOVE)>
            <button type="button" class="bare srow away" id="cs-remove" disabled=f.off on:click=ask><span class="text"><span class="title">{w().camera_settings.remove_this_camera}</span></span></button>
        </Show>
        {q.view(REMOVE)}
    }
}
