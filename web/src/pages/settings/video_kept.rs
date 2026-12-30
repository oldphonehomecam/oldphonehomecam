//! How long a home keeps its videos, and where: a row that opens in place.

use crate::actions::saving::saver::Saver;
use crate::actions::settings::retention_set::HomeStore;
use crate::actions::settings::why_fixed::home_off;
use crate::actions::state::ctx::Ctx;
use crate::actions::state::home_ctx::HomeCtx;
use crate::actions::wording::places::days_words;
use crate::components::choices::off_line;
use crate::components::fold::Fold;
use crate::components::question::Question;
use crate::locales::{fill, w};
use crate::services::retention::{days_of, places_on};
use domain::Retention;
use leptos::prelude::*;

/// How long a home keeps its videos, and where (owner): a row that opens in place. Each choice saves
/// itself; one that deletes video asks first.
#[component]
pub(crate) fn VideoKept(home: HomeCtx) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let (s, q, open) = (
        Saver::new(HomeStore { ctx, home }),
        Question::new(),
        RwSignal::new(false),
    );
    let why = Memo::new(move |_| home_off(ctx, home));
    let k = Kept {
        ctx,
        home,
        s,
        q,
        off: Signal::derive(move || why.with(Option::is_some)),
        has_cloud: Memo::new(move |_| home.info.with(|s| s.cloud)),
        cloud_only: Memo::new(move |_| home.cloud_only(ctx)),
        keep: s.get(|k| *k),
    };
    let line = Signal::derive(move || k.line());
    view! {
        <Fold title=Signal::stored(w().retention.how_long_theyre_kept.to_string()) line=line open=open id=format!("keep-{}", home.info.with_untracked(|s| s.id.clone()))>
            {off_line(why.into())}{k.place(1)}{k.place(2)}{k.place(0)}
            <p class="hint">{w().retention.space_low_hint}</p>
        </Fold>
    }
}

/// Where and how long a home keeps video, as its row edits it: camera 0, home 1, cloud 2.
#[derive(Clone, Copy)]
pub(crate) struct Kept {
    pub(crate) ctx: Ctx,
    pub(crate) home: HomeCtx,
    pub(crate) s: Saver<HomeStore>,
    pub(crate) q: Question,
    pub(crate) off: Signal<bool>,
    pub(crate) has_cloud: Memo<bool>,
    pub(crate) cloud_only: Memo<bool>,
    pub(crate) keep: Signal<Retention>,
}

impl Kept {
    /// camera 0, home 1, cloud 2: offered here
    pub(crate) fn offered(self, i: usize) -> bool {
        if i < 2 {
            !self.cloud_only.get()
        } else {
            self.has_cloud.get()
        }
    }

    pub(crate) fn names() -> [&'static str; 3] {
        [
            w().retention.on_each_camera,
            w().retention.at_home_heading,
            w().retention.in_the_cloud_heading,
        ]
    }

    pub(crate) fn line(self) -> String {
        let names = Self::names();
        let k = self.keep.get();
        let (days, on) = (days_of(&k), places_on(k.places));
        let parts: Vec<String> = (0..3)
            .filter(|&i| on[i] && self.offered(i))
            .map(|i| {
                if i == 0 {
                    fill(
                        w().camera_settings.camera_max,
                        &[("label", &names[0]), ("size", &k.camera_gb)],
                    )
                } else {
                    fill(
                        w().retention.storage_duration,
                        &[("name", &names[i]), ("duration", &days_words(days[i], i == 2, false))],
                    )
                }
            })
            .collect();
        let base = if parts.is_empty() {
            w().retention.nowhere.into()
        } else {
            parts.join(" · ")
        };
        if self.off.get() {
            format!("{base} · {}", w().settings_page.offline_read_only)
        } else {
            base
        }
    }
}
