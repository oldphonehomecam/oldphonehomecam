//! A camera's settings: a screen of its own.

use crate::actions::saving::saver::Saver;
use crate::actions::settings::camera_store::CameraStore;
use crate::actions::settings::gone::Gone;
use crate::actions::settings::why_fixed::{camera_off, is_cloud_camera};
use crate::actions::state::ctx::Ctx;
use crate::actions::state::home_ctx::HomeCtx;
use crate::adapters::page::focus_soon;
use crate::adapters::{android, page};
use crate::components::choices::off_line;
use crate::components::header::Header;
use crate::components::place::setting::PlaceSetting;
use crate::components::question::Question;
use crate::components::wifi::setting::WifiSetting;
use crate::locales::{fill, w};
use crate::pages::camera_settings::more::{more, voice};
use crate::pages::camera_settings::name::NameField;
use crate::pages::camera_settings::own_place::own_place;
use crate::pages::camera_settings::picture::{looks, quality, turned};
use crate::pages::camera_settings::remove::{put_away, remove_row};
use domain::Camera;
use leptos::prelude::*;

/// A camera's settings, shared by the page's parts.
#[derive(Clone, Copy)]
pub(crate) struct CameraForm {
    pub(crate) ctx: Ctx,
    pub(crate) home: HomeCtx,
    pub(crate) id: StoredValue<String>,
    pub(crate) camera: Memo<Option<Camera>>,
    pub(crate) name: Memo<String>,
    pub(crate) s: Saver<CameraStore>,
    pub(crate) q: Question,
    /// why nothing can be changed now
    pub(crate) why: Signal<Option<String>>,
    pub(crate) off: Signal<bool>,
}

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
    let id = camera
        .with_untracked(|c| c.as_ref().map(|c| c.id.clone()))
        .unwrap_or_default();
    let store = CameraStore {
        ctx,
        home,
        home_id: home.info.with_untracked(|s| s.id.clone()),
        id: id.clone(),
    };
    let why = {
        let id = id.clone();
        Memo::new(move |_| camera_off(ctx, home, &id))
    };
    let f = CameraForm {
        ctx,
        home,
        id: StoredValue::new(id),
        camera,
        name,
        s: Saver::new(store),
        q: Question::new(),
        why: why.into(),
        off: Signal::derive(move || why.with(Option::is_some)),
    };
    focus_soon("#cs-title");
    page::window().scroll_to_with_x_and_y(0.0, 0.0);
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
