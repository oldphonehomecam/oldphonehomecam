//! Who was off on a summed-up day: a line for one camera, or one for all with their times behind it.

use crate::actions::recap::read_recap::known_gaps;
use crate::actions::recap::recap_words::{off_ms, was_off};
use crate::actions::wording::lengths::length;
use crate::actions::wording::lists::and;
use crate::locales::{fill, w};
use crate::pages::recap::summary::SummedUp;
use domain::CameraRecap;
use leptos::prelude::*;

impl SummedUp {
    /// Who was off: for all in one line, the `times` behind it; for one camera its times.
    pub(crate) fn off(self, times: RwSignal<bool>) -> Option<AnyView> {
        let Self { home, tz, only, .. } = self;
        self.r.with_value(|r| {
            let of: Vec<CameraRecap> = known_gaps(home, r).into_iter().filter(|c| !c.gaps.is_empty() && only.with(|o| o.as_ref().is_none_or(|o| *o == c.camera))).cloned().collect();
            let lines: Vec<String> = tz.with_value(|tz| of.iter().map(|c| was_off(c, r, tz)).collect());
            match of.as_slice() {
                [] => None,
                [one] if one.gaps.len() < 3 => Some(view! { <p class="listnote">{lines[0].clone()}</p> }.into_any()),
                _ => {
                    let total = |c: &CameraRecap| fill(w().recap.camera_off_time, &[("name", &c.name), ("duration", &(length((off_ms(c) / 60_000).max(1) * 60, false)))]);
                    let words = fill(w().recap.off_for_a_while, &[("value", &and(&of.iter().map(total).collect::<Vec<_>>()))]);
                    Some(view! {
                        <p class="listnote">{words}" "<button type="button" class="quiet" aria-expanded=move || times.get().to_string() on:click=move |_| times.update(|t| *t = !*t)>{move || if times.get() { w().recap.when_open } else { w().recap.when_closed }}</button></p>
                        <Show when=move || times.get()>{lines.iter().map(|l| view! { <p class="listnote">{l.clone()}</p> }).collect_view()}</Show>
                    }.into_any())
                }
            }
        })
    }
}
