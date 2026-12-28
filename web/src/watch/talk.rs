//! Talking to whoever is near a camera (docs/design/02-camera-view.md, Talk): the owner holds the
//! button, speaks, lets go, and the camera plays it. A quick tap starts it too, and the next one
//! sends it, for who can't hold a button. Also the camera's settings for it.

use crate::locales::{fill, w};

use leptos::prelude::*;
use leptos::task::spawn_local;
use protocol::Action;
use protocol::voice::{MAX_S, RATE, VOLUME};

use super::{Ctx, reason};
use crate::client::Client;
use crate::sound::{self, Mic, NoMic};
use crate::util::{Res, mono, sleep};

/// Held at least this long, letting go sends it; shorter is a tap, and it goes on.
const HOLD_S: f64 = 0.5;
/// Less than this is nobody speaking.
const LEAST_S: f64 = 0.4;

/// Play `pcm` on a camera; done once it starts to.
async fn say(c: &Client, home_id: String, camera: String, pcm: &[i16], volume: Option<u8>) -> Res<()> {
    let sent = c.act(Action::Say { home_id, camera, sound: protocol::voice::encode(pcm), volume });
    match futures::future::select(Box::pin(sent), Box::pin(sleep(40_000))).await {
        futures::future::Either::Left((r, _)) => r.map_err(|e| reason(&e)),
        futures::future::Either::Right(_) => Err(w().talk.no_answer_came.into()),
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Now {
    Idle,
    /// waiting for the microphone (or for the person to allow it)
    Opening,
    Speaking,
    Sending,
    Playing,
}

#[derive(Clone, Copy)]
struct T {
    ctx: Ctx,
    home_id: StoredValue<String>,
    id: StoredValue<String>,
    name: Memo<String>,
    now: RwSignal<Now>,
    /// the button is down
    held: RwSignal<bool>,
    /// when it went down
    since: StoredValue<f64>,
    /// seconds spoken
    secs: RwSignal<u32>,
    mic: StoredValue<Option<Mic>, LocalStorage>,
    /// how it went, and whether that's a problem
    line: RwSignal<Option<(String, bool)>>,
}

impl T {
    fn tell(self, text: String, bad: bool) {
        self.ctx.frame.say(text.clone(), bad);
        self.line.try_set(Some((text, bad)));
    }

    /// The button goes down: start, or, when it went on after a tap, send.
    fn press(self) {
        match self.now.get_untracked() {
            Now::Idle => {}
            Now::Speaking => return self.send(),
            _ => return,
        }
        self.held.set(true);
        self.since.set_value(mono());
        self.line.set(None);
        self.now.set(Now::Opening);
        spawn_local(async move {
            let opened = Mic::open().await;
            // the page moved on: the microphone goes with `opened`
            if self.now.try_get_untracked() != Some(Now::Opening) {
                return;
            }
            match opened {
                Ok(m) => {
                    self.mic.set_value(Some(m));
                    self.secs.set(0);
                    self.now.set(Now::Speaking);
                    self.count().await;
                }
                Err(e) => {
                    self.now.set(Now::Idle);
                    let why = match e {
                        NoMic::Blocked => w().talk.your_browser_blocks_the_microphone,
                        NoMic::Missing => w().talk.this_device_has_no_microphone,
                        NoMic::Insecure => w().talk.browsers_allow_the_microphone_only,
                        NoMic::Failed => w().talk.the_microphone_didnt_start_try,
                    };
                    self.tell(fill(w().talk.mic_error, &[("why", &why)]), true);
                }
            }
        });
    }

    /// The seconds on the button; at the most a message holds, it's sent.
    async fn count(self) {
        let from = mono();
        while self.now.try_get_untracked() == Some(Now::Speaking) {
            let s = mono() - from;
            if s >= f64::from(MAX_S) {
                return self.send();
            }
            self.secs.set(s as u32);
            sleep(200).await;
        }
    }

    /// The button comes up.
    fn release(self) {
        if self.held.get_untracked() {
            self.held.set(false);
            if self.now.get_untracked() == Now::Speaking && mono() - self.since.get_value() >= HOLD_S {
                self.send();
            }
        }
    }

    /// Forget what was said.
    fn cancel(self) {
        self.held.set(false);
        if matches!(self.now.get_untracked(), Now::Opening | Now::Speaking) {
            self.mic.set_value(None);
            self.now.set(Now::Idle);
            self.ctx.frame.say(w().talk.canceled, false);
        }
    }

    fn send(self) {
        let Some(mic) = self.mic.try_update_value(Option::take).flatten() else { return };
        self.held.set(false);
        self.now.set(Now::Sending);
        spawn_local(async move {
            let r = self.sent(mic).await;
            let name = self.name.try_get_untracked().unwrap_or_default();
            match r {
                Ok(secs) => {
                    self.now.try_set(Now::Playing);
                    self.tell(fill(w().talk.is_playing_it, &[("name", &name)]), false);
                    sleep((secs * 1000.0) as i32).await;
                    let done = fill(w().talk.played_on, &[("name", &name)]);
                    self.line.try_set(Some((done.clone(), false)));
                    self.now.try_set(Now::Idle);
                    sleep(4_000).await;
                    if self.line.try_with_untracked(|l| l.as_ref().is_some_and(|l| l.0 == done)) == Some(true) {
                        self.line.set(None);
                    }
                }
                Err(e) => {
                    self.now.try_set(Now::Idle);
                    self.tell(e, true);
                }
            }
        });
    }

    /// What was said is on its way, and starts to play; how long it is, seconds.
    async fn sent(self, mic: Mic) -> Res<f64> {
        let pcm = mic.finish().await.map_err(|e| fill(w().talk.couldnt_record_it_try_again, &[("value", &reason(&e))]))?;
        let secs = pcm.len() as f64 / f64::from(RATE);
        if secs < LEAST_S {
            return Err(w().talk.that_was_too_short_hold.into());
        }
        let c = self.ctx.client.try_get_untracked().flatten().ok_or_else(|| w().talk.not_connected_try_again_when)?;
        let (Some(home_id), Some(id)) = (self.home_id.try_get_value(), self.id.try_get_value()) else { return Err(String::new()) };
        say(&c, home_id, id, &pcm, None).await.map_err(|e| fill(w().talk.it_wasnt_played, &[("e", &e)]))?;
        Ok(secs)
    }
}

/// Under the live video: hold, speak, let go.
#[component]
pub(super) fn Talk(home_id: String, id: String, name: Memo<String>) -> impl IntoView {
    let t = T {
        ctx: expect_context::<Ctx>(),
        home_id: StoredValue::new(home_id),
        id: StoredValue::new(id),
        name,
        now: RwSignal::new(Now::Idle),
        held: RwSignal::new(false),
        since: StoredValue::new(0.0),
        secs: RwSignal::new(0),
        mic: StoredValue::new_local(None),
        line: RwSignal::new(None),
    };
    let label = move || match t.now.get() {
        Now::Idle => w().talk.hold_to_talk.to_string(),
        Now::Opening => w().talk.opening_the_microphone.into(),
        Now::Speaking => fill(w().talk.talk_0, &[("value", &(if t.held.get() { w().talk.let_go_to_send } else { w().talk.tap_to_send })), ("value2", &format!("{:02}", t.secs.get()))]),
        Now::Sending => w().talk.sending.into(),
        Now::Playing => w().talk.playing.into(),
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
            <button type="button" class="hold" class:on=move || t.now.get() == Now::Speaking aria-describedby="talk-how" disabled=move || matches!(t.now.get(), Now::Sending | Now::Playing)
                on:pointerdown=down on:pointerup=move |_| t.release() on:pointercancel=move |_| t.cancel() on:click=click on:contextmenu=move |e| e.prevent_default()
                on:keydown=move |e| if is_key(&e) { e.prevent_default(); if !e.repeat() { t.press(); } }
                on:keyup=move |e| if is_key(&e) { e.prevent_default(); t.release(); }>
                <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true">
                    <rect x="9" y="3" width="6" height="11" rx="3"></rect><path d="M5 11a7 7 0 0 0 14 0M12 18v3"></path>
                </svg>
                <span>{label}</span>
            </button>
            <Show when=move || t.now.get() == Now::Speaking && !t.held.get()>
                <button type="button" class="quiet" on:click=move |_| t.cancel()>{w().shared.cancel}</button>
            </Show>
            <p class="hint" id="talk-how" class:bad=move || t.line.with(|l| l.as_ref().is_some_and(|l| l.1))>
                {move || t.line.get().map_or_else(|| match t.now.get() {
                    Now::Speaking => w().talk.speak_now.to_string(),
                    _ => fill(w().talk.plays_it_on_its_speaker, &[("name", &t.name.get())]),
                }, |l| l.0)}
            </p>
        </div>
    }
}

/// A camera's settings for it: how loud, and a sound to try that.
#[component]
pub(super) fn VoiceFields(home_id: Signal<String>, id: String, #[prop(into)] volume: Signal<Option<u8>>, set: Callback<u8>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let busy = RwSignal::new(false);
    let line = RwSignal::new(String::new());
    let now = move || volume.get().unwrap_or(VOLUME);
    let id = StoredValue::new(id);
    let try_it = move |_| {
        let Some(c) = ctx.client.get_untracked() else { return };
        busy.set(true);
        line.set(String::new());
        spawn_local(async move {
            let r = say(&c, home_id.get_untracked(), id.get_value(), &sound::chime(), Some(untrack(now))).await;
            busy.try_set(false);
            let text = r.map_or_else(|e| fill(w().talk.it_wasnt_played, &[("e", &e)]), |()| w().talk.played_did_you_hear_three.into());
            ctx.frame.say(text.clone(), false);
            line.try_set(text);
        });
    };
    let odd = move || ![40, VOLUME, 100].contains(&now());
    view! {
        <fieldset>
            <legend>{w().talk.your_voice}</legend>
            <p class="hint">{w().talk.while_you_watch_live_hold}</p>
            <div class="cs-num">
                <label for="cs-voice">{w().talk.volume}</label>
                <select id="cs-voice" aria-describedby="cs-h7" prop:value=move || now().to_string() on:change=move |e| set.run(event_target_value(&e).parse().unwrap_or(VOLUME))>
                    {move || odd().then(|| view! { <option value=now().to_string()>{fill(w().talk.volume_percent, &[("n", &now())])}</option> })}
                    <option value="40">{w().talk.quiet}</option>
                    <option value=VOLUME.to_string()>{w().talk.normal}</option>
                    <option value="100">{w().talk.loud}</option>
                </select>
            </div>
            <p class="hint" id="cs-h7">{w().talk.the_android_app_sets_the}</p>
            <div class="actions">
                <button type="button" class="secondary" disabled=busy aria-busy=move || busy.get().to_string() on:click=try_it>{w().talk.play_a_test_sound}</button>
                <span class="hint" role="status">{line}</span>
            </div>
        </fieldset>
    }
}
