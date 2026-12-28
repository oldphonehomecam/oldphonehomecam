//! How long one place keeps video.

use crate::actions::settings::retention_set::RetentionSet;
use crate::actions::wording::places::{cloud_cap, days_words};
use crate::components::choices::choices;
use crate::locales::{fill, w};
use crate::pages::settings::video_kept::Kept;
use crate::services::retention::days_of;
use leptos::prelude::*;

impl Kept {
    /// The most each camera keeps.
    pub(crate) fn space(self) -> AnyView {
        let Self { s, off, .. } = self;
        let list = || {
            [4, 8, 16, 32]
                .iter()
                .map(|g| (*g, fill(w().retention.size_gb, &[("g", &g)]), ""))
                .collect::<Vec<_>>()
        };
        view! {
            <div class="indent">{choices(w().retention.at_most_on_each_camera, list, s.get(|k| k.camera_gb), |g| fill(w().retention.size_gb, &[("g", &g)]), off, move |g| s.choose(RetentionSet::Gb(g)))}</div>
            {s.note(36)}
        }
        .into_any()
    }

    /// How long the home (1) or the cloud (2) keeps.
    pub(crate) fn days(self, i: usize) -> AnyView {
        let Self { ctx, s, q, off, .. } = self;
        if i == 0 {
            return self.space();
        }
        let cloud = i == 2;
        let list = move || {
            let most = if cloud { cloud_cap(ctx) } else { None };
            let mut v: Vec<(u32, String, &'static str)> = [7, 30, 90]
                .into_iter()
                .filter(|d| most.is_none_or(|c| *d < c))
                .map(|d| (d, fill(w().retention.days, &[("d", &d)]), ""))
                .collect();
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
                let text = fill(
                    if cloud {
                        w().retention.age_cloud
                    } else {
                        w().retention.age_home
                    },
                    &[("age", &days_words(days, cloud, false))],
                );
                q.ask(
                    33 + i as u8,
                    text,
                    (w().retention.delete_and_save, w().settings.saving),
                    format!("#keep-place-{i}"),
                    move || {
                        s.choose_asked(c.clone());
                        q.close();
                    },
                );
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
    }
}
