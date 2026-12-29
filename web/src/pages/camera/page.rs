//! The camera page (`/camera`): name this device, start it as one of the home's cameras, and see from
//! across the room whether it is on. One band says what the camera does (on, recording, not recording:
//! three shapes, three words); its second line says what's in the way. The recording itself is
//! [`crate::actions::filming`].

use crate::actions::filming::left_camera::left_camera;
use crate::actions::filming::pair_link::redeem_pair_link;
use crate::actions::filming::record_for::follow_lacks;
use crate::actions::filming::this_camera::ThisCamera;
use crate::actions::frame::Frame;
use crate::actions::homes::follow_answers::{at_home, follow_answers};
use crate::actions::state::use_home::use_home;
use crate::adapters::page::focus_soon;
use crate::components::login::whole_page::LoginForm;
use crate::locales::{rich, w};
use crate::models::camera_page::Lacks;
use crate::pages::camera::homes::{elsewhere, no_home_yet};
use leptos::prelude::*;

#[component]
pub fn CameraPage() -> impl IntoView {
    // here again: nothing was left
    left_camera();
    let frame = expect_context::<Frame>();
    let found = use_home();
    let pair = redeem_pair_link();
    let (signed_in, homes, reload) = (found.signed_in, found.found, found.reload);
    let on = RwSignal::new(false);
    // while on, the band says what can't be reached
    let down = follow_answers(found, on.into());
    let lan = Memo::new(move |_| found.lan.get() || (down.get() && at_home()));
    let lacks = follow_lacks(found, down, lan, pair);
    let c = ThisCamera::new(frame, found, on, lan, lacks, pair);
    c.follow(down);
    let logged_in = Callback::new(move |()| {
        frame.say(w().shared.logged_in, false);
        reload.run(());
        focus_soon("#camera-h1");
    });
    let shown = move || c.home.with(Option::is_some);
    view! {
        <div class="camera-page" class:on=move || c.on.get() class:login-page=move || lacks.get() == Some(Lacks::Login)>
            <div class="camera-head">
                <h1 id="camera-h1" tabindex="-1">{move || if c.on.get() { view! { <span translate="no">{c.name.get().trim().to_string()}</span> }.into_any() } else { w().shared.use_as_camera.into_any() }}</h1>
                {move || shown().then(|| view! { <p class="lead">{rich(w().camera_page.for_home, |key| (key == "home").then(|| view! { <span translate="no">{c.home_name.get()}</span> }.into_any()))}</p> })}
                {move || c.home.get().filter(|_| !lan.get() && !c.on.get()).and_then(|h| elsewhere(&h.id, homes.get()))}
            </div>
            {move || pair.err.get().map(|e| view! { <p class="field-error" role="alert">{e}</p> })}
            {move || no_home_yet(lacks, homes, logged_in)}
            <Show when=shown>{c.band()}</Show>
            <Show when=move || c.joining.get() && !signed_in.get()>
                <div class="camera-login login-page"><LoginForm on_done=logged_in /></div>
            </Show>
            <Show when=move || c.on.get()>{c.who()}</Show>
            <div class="camera-pic" hidden=move || !shown()>{c.stage()}</div>
            <Show when=shown>
                <div class="camera-rest"><Show when=move || c.on.get() fallback=move || c.off_view()>{c.on_view()}</Show></div>
                {c.bar()}
            </Show>
        </div>
    }
}
