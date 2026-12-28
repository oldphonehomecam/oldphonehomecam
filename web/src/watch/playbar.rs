//! The controls over a recording: play and pause, 10 seconds back and on, and a line to go
//! anywhere in it. The browser's own wait until all of a video is here before they show its
//! length; these know it from the start, and what isn't here yet is fetched when it's asked for.

use crate::locales::{fill, w};

use leptos::html::{Div, Video};
use leptos::prelude::*;
use wasm_bindgen::{JsCast, JsValue};

use crate::player::ranges;
use crate::util;

/// the buttons at the sides, and a double tap
const JUMP: f64 = 10.0;
/// an arrow key
const STEP: f64 = 5.0;
/// they hide this long after the last touch, while it plays
const SHOWN_MS: i64 = 3_000;
const DOUBLE_MS: i64 = 300;

/// "0:07", "12:40"
fn clock(secs: f64) -> String {
    // the end of a 5:00 video can be a hair before it
    let s = (secs.max(0.0) + 0.1) as u32;
    format!("{}:{:02}", s / 60, s % 60)
}

/// What the video says of itself, read a few times a second.
#[derive(Clone, PartialEq, Default)]
struct State {
    at: f64,
    paused: bool,
    /// it would play, and what comes next isn't here yet
    waits: bool,
    /// seconds; 0 until known
    len: f64,
    /// what is here already: from, to
    here: Vec<(f64, f64)>,
}

fn state_of(v: &web_sys::HtmlVideoElement, len: Option<f64>) -> State {
    let d = v.duration();
    State { at: v.current_time(), paused: v.paused(), waits: !v.paused() && v.ready_state() < 3, len: if d.is_finite() && d > 0.0 { d } else { len.unwrap_or(0.0) }, here: ranges(&v.buffered()) }
}

/// The share of the line (0 to 1) under the pointer.
fn share_at(e: &leptos::ev::PointerEvent) -> Option<f64> {
    let r = e.current_target()?.dyn_into::<web_sys::Element>().ok()?.get_bounding_client_rect();
    Some(((e.client_x() - r.left()) / r.width().max(1.0)).clamp(0.0, 1.0))
}

/// `whole` over the whole screen, or only its video where a page can't do that (iPhones).
pub(super) fn fill_screen(whole: &web_sys::HtmlDivElement, video: &web_sys::HtmlVideoElement) {
    if !util::call(whole, "requestFullscreen", &JsValue::UNDEFINED) {
        util::call(video, "webkitEnterFullscreen", &JsValue::UNDEFINED);
    }
}

#[derive(Clone, Copy)]
struct Bar {
    video: NodeRef<Video>,
    /// what fills the screen: the video with these controls
    whole: NodeRef<Div>,
    len: Signal<Option<f64>>,
    now: RwSignal<State>,
    /// the line is held here
    held: RwSignal<Option<f64>>,
    shown: RwSignal<bool>,
    touched: StoredValue<i64>,
    /// the last tap: when, and on which half
    tap: StoredValue<(i64, bool)>,
    /// "10 s" at a side, after a jump
    jumped: RwSignal<Option<bool>>,
}

impl Bar {
    fn read(self) {
        let Some(v) = self.video.try_get_untracked().flatten() else { return };
        let s = state_of(&v, self.len.get_untracked());
        let rests = s.paused || s.waits;
        let over = self.held.with_untracked(Option::is_none) && !rests && util::now_ms() - self.touched.get_value() > SHOWN_MS;
        if self.now.with_untracked(|n| *n != s) {
            self.now.set(s);
        }
        // over a picture that stands still they stay
        if self.shown.get_untracked() == over && (over || rests) {
            self.shown.set(!over);
        }
    }

    fn poke(self) {
        self.touched.set_value(util::now_ms());
        if !self.shown.get_untracked() {
            self.shown.set(true);
        }
    }

    fn toggle(self) {
        self.poke();
        if let Some(v) = self.video.get_untracked() {
            if v.paused() {
                util::play(&v);
            } else {
                let _ = v.pause();
            }
            self.read();
        }
    }

    fn seek(self, to: f64) {
        self.poke();
        let Some(v) = self.video.get_untracked() else { return };
        let ended = v.ended();
        let len = self.now.with_untracked(|n| n.len);
        v.set_current_time(to.clamp(0.0, (len - 0.1).max(0.0)));
        if ended {
            util::play(&v);
        }
        self.read();
    }

    fn jump(self, by: f64) {
        if let Some(v) = self.video.get_untracked() {
            self.seek(v.current_time() + by);
        }
    }

    /// A jump that says so at its side.
    fn jump_side(self, on: bool) {
        self.jump(if on { JUMP } else { -JUMP });
        self.jumped.set(Some(on));
        let mine = self.touched.get_value();
        set_timeout(
            move || {
                if self.touched.try_get_value() == Some(mine) {
                    self.jumped.try_set(None);
                }
            },
            std::time::Duration::from_millis(600),
        );
    }

    /// A tap on the picture: a mouse plays and pauses, a finger shows and hides the controls,
    /// and twice at a side jumps.
    fn picture(self, e: &leptos::ev::MouseEvent) {
        let Some(el) = e.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) else { return };
        if util::get(e, "pointerType").as_string().as_deref() == Some("mouse") {
            return self.toggle();
        }
        let r = el.get_bounding_client_rect();
        let x = (e.client_x() - r.left()) / r.width().max(1.0);
        let (now, right) = (util::now_ms(), x > 0.5);
        let (was, side) = self.tap.get_value();
        self.tap.set_value((now, right));
        if now - was < DOUBLE_MS && side == right && !(0.35..=0.65).contains(&x) {
            self.jump_side(right);
        } else if self.shown.get_untracked() && !self.now.with_untracked(|n| n.paused || n.waits) {
            self.shown.set(false);
        } else {
            self.poke();
        }
    }

    fn full(self) {
        self.poke();
        let (Some(whole), Some(video)) = (self.whole.get_untracked(), self.video.get_untracked()) else { return };
        let doc = util::window().document().expect("a document");
        if util::get(&doc, "fullscreenElement").is_object() {
            util::call(&doc, "exitFullscreen", &JsValue::UNDEFINED);
        } else {
            fill_screen(&whole, &video);
        }
    }

    fn key(self, e: &leptos::ev::KeyboardEvent) {
        if e.ctrl_key() || e.meta_key() || e.alt_key() {
            return;
        }
        let on_button = e.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()).is_some_and(|t| t.tag_name() == "BUTTON");
        match e.key().as_str() {
            " " if on_button => return,
            " " | "k" => self.toggle(),
            "ArrowLeft" => self.jump(-STEP),
            "ArrowRight" => self.jump(STEP),
            "j" => self.jump(-JUMP),
            "l" => self.jump(JUMP),
            "Home" => self.seek(0.0),
            "End" => self.seek(f64::MAX),
            "f" => self.full(),
            _ => return,
        }
        e.prevent_default();
        e.stop_propagation();
    }
}

/// `len`: how long it is, when the video itself doesn't know yet. `quiet`: something else is
/// written over the middle of the picture.
#[component]
pub(super) fn PlayBar(video: NodeRef<Video>, whole: NodeRef<Div>, #[prop(into)] len: Signal<Option<f64>>, #[prop(into)] quiet: Signal<bool>) -> impl IntoView {
    let b = Bar {
        video,
        whole,
        len,
        now: RwSignal::new(State::default()),
        held: RwSignal::new(None),
        shown: RwSignal::new(true),
        touched: StoredValue::new(util::now_ms()),
        tap: StoredValue::new((0, false)),
        jumped: RwSignal::new(None),
    };
    b.read();
    let timer = StoredValue::new_local(Some(util::Interval::new(200, move || b.read())));
    on_cleanup(move || timer.set_value(None));

    let total = Memo::new(move |_| b.now.with(|n| n.len));
    let paused = Memo::new(move |_| b.now.with(|n| n.paused));
    let waits = Memo::new(move |_| b.now.with(|n| n.waits));
    let at = move || b.held.get().unwrap_or_else(|| b.now.with(|n| n.at));
    let pct = move |t: f64| if total.get() > 0.0 { (t / total.get()).clamp(0.0, 1.0) * 100.0 } else { 0.0 };
    let words = move || fill(w().playback.position, &[("elapsed", &clock(at())), ("total", &clock(total.get()))]);

    let down = move |e: leptos::ev::PointerEvent| {
        if e.button() != 0 {
            return;
        }
        if let Some(el) = e.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) {
            let _ = el.set_pointer_capture(e.pointer_id());
        }
        b.poke();
        b.held.set(share_at(&e).map(|x| x * total.get_untracked()));
    };
    let moved = move |e: leptos::ev::PointerEvent| {
        if b.held.with_untracked(Option::is_none) {
            return;
        }
        let Some(t) = share_at(&e).map(|x| x * total.get_untracked()) else { return };
        b.held.set(Some(t));
        // the picture follows the finger through what is here
        if b.now.with_untracked(|n| n.here.iter().any(|h| h.0 <= t && t < h.1))
            && let Some(v) = video.get_untracked()
            && !v.seeking()
        {
            v.set_current_time(t);
        }
    };
    let up = move |_| {
        if let Some(t) = b.held.get_untracked() {
            b.seek(t);
            b.held.set(None);
        }
    };
    view! {
        <div class="vc" class:on=move || b.shown.get() on:keydown=move |e| b.key(&e) on:focusin=move |_| b.poke()
            on:pointermove=move |e| if e.pointer_type() == "mouse" { b.poke() }>
            <div class="vc-pic" on:click=move |e| b.picture(&e)></div>
            {move || b.jumped.get().map(|on| view! { <span class="vc-jumped" class:right=on aria-hidden="true">{if on { w().playback.playback_10_s } else { w().playback.playback_10_s_2 }}</span> })}
            <Show when=move || !quiet.get()>
                <div class="vc-mid">
                    <button aria-label=w().playback.back_10_seconds on:click=move |_| b.jump(-JUMP)><Skip on=false /></button>
                    <button class="play" class:waits=move || waits.get() aria-label=move || if paused.get() { w().playback.play } else { w().playback.pause } on:click=move |_| b.toggle()>
                        <svg viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
                            <path d=move || if paused.get() { "M8 5v14l11-7z" } else { "M7 5h3.5v14H7zM13.5 5H17v14h-3.5z" }></path>
                        </svg>
                    </button>
                    <button aria-label=w().playback.forward_10_seconds on:click=move |_| b.jump(JUMP)><Skip on=true /></button>
                </div>
            </Show>
            <div class="vc-bar">
                <span class="vc-time">{words}</span>
                <button aria-label=w().playback.full_screen on:click=move |_| b.full()>
                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="M4 9V4h5M15 4h5v5M20 15v5h-5M9 20H4v-5"></path></svg>
                </button>
                <div class="vc-line" class:held=move || b.held.with(Option::is_some) role="slider" tabindex="0" aria-label=w().playback.where_in_the_video aria-valuemin="0"
                    aria-valuemax=move || total.get().round() aria-valuenow=move || at().round() aria-valuetext=words
                    on:pointerdown=down on:pointermove=moved on:pointerup=up on:pointercancel=move |_| b.held.set(None)>
                    <span class="track">
                        {move || b.now.with(|n| n.here.clone()).into_iter().map(|(f, t)| view! { <i class="here" style=format!("left:{:.2}%;width:{:.2}%", pct(f), pct(t) - pct(f))></i> }).collect_view()}
                        <i class="done" style:width=move || format!("{:.2}%", pct(at()))></i>
                    </span>
                    <i class="knob" style:left=move || format!("{:.2}%", pct(at()))></i>
                </div>
            </div>
        </div>
    }
}

/// A turning arrow around "10".
#[component]
fn Skip(on: bool) -> impl IntoView {
    view! {
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <g transform=if on { "translate(24 0) scale(-1 1)" } else { "" }><path d="M4.5 9.5a8.3 8.3 0 1 1-.6 4.5M4.2 4.6v5h5"></path></g>
            <text x="12.3" y="16" text-anchor="middle" font-size="7.5" font-weight="700" fill="currentColor" stroke="none">"10"</text>
        </svg>
    }
}
