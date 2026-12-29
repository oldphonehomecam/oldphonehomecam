//! A camera's settings: a screen of its own.

use crate::actions::settings::gone::Gone;
use crate::actions::settings::why_fixed::is_cloud_camera;
use crate::actions::state::ctx::Ctx;
use crate::actions::state::home_ctx::HomeCtx;
use crate::adapters::android;
use crate::adapters::{page::focus_soon, scroll::scroll_to};
use crate::components::choices::off_line;
use crate::components::header::Header;
use crate::components::place::setting::PlaceSetting;
use crate::components::wifi::setting::WifiSetting;
use crate::locales::{fill, w};
use crate::pages::camera_settings::form::CameraForm;
use crate::pages::camera_settings::more::{more, voice};
use crate::pages::camera_settings::name::NameField;
use crate::pages::camera_settings::own_place::own_place;
use crate::pages::camera_settings::picture::{looks, quality, turned};
use crate::pages::camera_settings::remove::{put_away, remove_row};
use domain::Camera;
use leptos::prelude::*;

/// A camera's settings (owner): a screen of its own. `back_to`: where Back goes, if not to the camera.
#[component]
pub(crate) fn CameraSettingsPage(
    home: HomeCtx,
    camera: Memo<Option<Camera>>,
    name: Memo<String>,
    back: Callback<()>,
    #[prop(optional)] back_to: Option<&'static str>,
    gone: Callback<Gone>,
) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let f = CameraForm::new(ctx, home, camera, name);
    focus_soon("#cs-title");
    scroll_to(0.0);
    let label = Signal::derive(move || back_to.map_or_else(|| name.get(), Into::into));
    let title = Signal::derive(move || fill(w().settings.settings, &[("name", &name.get())]));
    let under = Signal::derive(move || {
        if ctx.homes.with(|v| v.len() > 1) {
            home.info.with(|s| s.name.clone())
        } else {
            String::new()
        }
    });
    let own_places = move || !f.id.with_value(|id| is_cloud_camera(ctx, home, id));
    let talks = move || {
        !android::in_app()
            && (camera.with(|c| c.as_ref().is_some_and(|c| c.talks)) || f.s.stored.with(|v| v.1.voice.is_some()))
    };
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
                <li>{remove_row(f, gone)}</li>
            </ul>
        </section>
    }
}
