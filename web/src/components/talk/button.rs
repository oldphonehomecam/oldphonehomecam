//! The button to talk with, under the live video.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::state::ctx::Ctx;
use crate::actions::talk::talking::{TalkNow, Talking};
use crate::adapters::clock::mono;
use crate::locales::{fill, w};
use leptos::prelude::*;

/// Under the live video: hold, speak, let go.
#[component]
pub(crate) fn Talk(home_id: String, id: String, name: Memo<String>) -> impl IntoView {
    let t = Talking {
        ctx: expect_context::<Ctx>(),
        home_id: StoredValue::new(home_id),
        id: StoredValue::new(id),
        name,
        now: RwSignal::new(TalkNow::Idle),
        held: RwSignal::new(false),
        since: StoredValue::new(0.0),
        secs: RwSignal::new(0),
        mic: StoredValue::new_local(None),
        line: RwSignal::new(None),
    };
    let is_key = |e: &leptos::ev::KeyboardEvent| matches!(e.key().as_str(), " " | "Enter");
    let down = move |e: leptos::ev::PointerEvent| {
        if e.button() == 0 {
            // a finger that slides off still holds it
            let b: web_sys::Element = event_target(&e);
            let _ = b.set_pointer_capture(e.pointer_id());
            t.press();
        }
    };
    // a screen reader's click comes without a finger or a key
    let click = move |e: leptos::ev::MouseEvent| {
        if e.detail() == 0 && mono() - t.since.get_value() > 1.0 {
            t.press();
            t.held.set(false);
        }
    };
    view! {
        <div class="talk">
            <button type="button" class="hold" class:on=move || t.now.get() == TalkNow::Speaking aria-describedby="talk-how" disabled=move || matches!(t.now.get(), TalkNow::Sending | TalkNow::Playing)
                on:pointerdown=down on:pointerup=move |_| t.release() on:pointercancel=move |_| t.cancel() on:click=click on:contextmenu=move |e| e.prevent_default()
                on:keydown=move |e| if is_key(&e) { e.prevent_default(); if !e.repeat() { t.press(); } }
                on:keyup=move |e| if is_key(&e) { e.prevent_default(); t.release(); }>
                <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true">
                    <rect x="9" y="3" width="6" height="11" rx="3"></rect><path d="M5 11a7 7 0 0 0 14 0M12 18v3"></path>
                </svg>
                <span>{move || talk_label(t)}</span>
            </button>
            <Show when=move || t.now.get() == TalkNow::Speaking && !t.held.get()>
                <button type="button" class="quiet" on:click=move |_| t.cancel()>{w().shared.cancel}</button>
            </Show>
            <p class="hint" id="talk-how" class:bad=move || t.line.with(|l| l.as_ref().is_some_and(|l| l.1))>
                {move || t.line.get().map_or_else(|| match t.now.get() {
                    TalkNow::Speaking => w().talk.speak_now.to_string(),
                    _ => fill(w().talk.plays_it_on_its_speaker, &[("name", &t.name.get())]),
                }, |l| l.0)}
            </p>
        </div>
    }
}

/// What the button says.
pub(crate) fn talk_label(t: Talking) -> String {
    match t.now.get() {
        TalkNow::Idle => w().talk.hold_to_talk.to_string(),
        TalkNow::Opening => w().talk.opening_the_microphone.into(),
        TalkNow::Speaking => fill(
            w().talk.talk_0,
            &[
                (
                    "value",
                    &(if t.held.get() {
                        w().talk.let_go_to_send
                    } else {
                        w().talk.tap_to_send
                    }),
                ),
                ("value2", &format!("{:02}", t.secs.get())),
            ],
        ),
        TalkNow::Sending => w().talk.sending.into(),
        TalkNow::Playing => w().talk.playing.into(),
    }
}
