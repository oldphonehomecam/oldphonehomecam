//! A camera's settings for the owner's voice.

use crate::actions::state::ctx::Ctx;
use crate::actions::talk::play_on::play_on;
use crate::actions::wording::reasons::reason;
use crate::locales::{fill, w};
use crate::services::voice_samples::chime;
use leptos::prelude::*;
use leptos::task::spawn_local;
use protocol::voice::VOLUME;

/// A camera's settings for it: how loud, and a sound to try that.
#[component]
pub(crate) fn VoiceFields(
    home_id: Signal<String>,
    id: String,
    #[prop(into)] volume: Signal<Option<u8>>,
    set: Callback<u8>,
) -> impl IntoView {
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
            let r = play_on(
                &c,
                home_id.get_untracked(),
                id.get_value(),
                &chime(),
                Some(untrack(now)),
            )
            .await;
            busy.try_set(false);
            let text = r.map_or_else(
                |e| fill(w().talk.it_wasnt_played, &[("e", &reason(&e))]),
                |()| w().talk.played_did_you_hear_three.into(),
            );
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
