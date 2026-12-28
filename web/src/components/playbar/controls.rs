//! The controls over a recording, drawn.

use crate::adapters::clock;
use crate::adapters::interval::Interval;
use crate::components::playbar::bar::{Bar, PlayState};
use crate::components::playbar::gestures::JUMP;
use crate::components::playbar::line::PlayLine;
use crate::locales::w;
use leptos::html::{Div, Video};
use leptos::prelude::*;

/// `len`: how long it is, when the video itself doesn't know yet. `quiet`: something else is
/// written over the middle of the picture.
#[component]
pub(crate) fn PlayBar(
    video: NodeRef<Video>,
    whole: NodeRef<Div>,
    #[prop(into)] len: Signal<Option<f64>>,
    #[prop(into)] quiet: Signal<bool>,
) -> impl IntoView {
    let b = Bar {
        video,
        whole,
        len,
        now: RwSignal::new(PlayState::default()),
        held: RwSignal::new(None),
        shown: RwSignal::new(true),
        touched: StoredValue::new(clock::now_ms()),
        tap: StoredValue::new((0, false)),
        jumped: RwSignal::new(None),
    };
    b.read();
    let timer = StoredValue::new_local(Some(Interval::new(200, move || b.read())));
    on_cleanup(move || timer.set_value(None));
    let l = PlayLine {
        b,
        total: Memo::new(move |_| b.now.with(|n| n.len)),
    };
    let paused = Memo::new(move |_| b.now.with(|n| n.paused));
    let waits = Memo::new(move |_| b.now.with(|n| n.waits));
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
                <span class="vc-time">{move || l.words()}</span>
                <button aria-label=w().playback.full_screen on:click=move |_| b.full()>
                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="M4 9V4h5M15 4h5v5M20 15v5h-5M9 20H4v-5"></path></svg>
                </button>
                {l.line()}
            </div>
        </div>
    }
}

/// A turning arrow around "10".
#[component]
pub(crate) fn Skip(on: bool) -> impl IntoView {
    view! {
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <g transform=if on { "translate(24 0) scale(-1 1)" } else { "" }><path d="M4.5 9.5a8.3 8.3 0 1 1-.6 4.5M4.2 4.6v5h5"></path></g>
            <text x="12.3" y="16" text-anchor="middle" font-size="7.5" font-weight="700" fill="currentColor" stroke="none">"10"</text>
        </svg>
    }
}
