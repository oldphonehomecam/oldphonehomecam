//! A day at a glance: how many videos each hour has.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::day::day_videos::DayVideos;
use crate::actions::wording::times::hour_short;
use crate::adapters::clock::now_ms;
use crate::adapters::home_clock::{DAY, clock, midnight};
use crate::locales::w;
use crate::services::day_groups::NEWEST;
use leptos::prelude::*;

/// The day at a glance: how many videos each hour has, and a way to go to one. For the keyboard and
/// screen readers it is one slider.
#[component]
pub(crate) fn Hours(
    d: DayVideos,
    camera: Signal<Option<String>>,
    /// of a finished day: the hours nobody was watching
    #[prop(default = Signal::stored(vec![]))]
    off_hours: Signal<Vec<usize>>,
) -> impl IntoView {
    let b = HourBar::new(d, camera, off_hours);
    let HourBar { counts, now, held, .. } = b;
    let far = move || midnight(d.day.get() + DAY / 2, &d.tz()) != midnight(d.day.get() + DAY / 2, "");
    // a day with a handful needs no chart
    let some = Memo::new(move |_| counts.with(|c| c.iter().sum::<usize>()) >= NEWEST);
    view! {
        <Show when=move || some.get()>
            <div class="hours">
                <div class="cols" role="slider" tabindex="0" aria-label=w().day.hour aria-valuemin="0" aria-valuemax="23" aria-valuenow=move || b.value() aria-valuetext=move || b.words(b.value())
                    on:pointerdown=move |e| b.down(&e) on:pointermove=move |e| b.moved(&e) on:pointerup=move |_| b.up() on:pointercancel=move |_| held.set(None) on:keydown=move |e| b.key(&e)>
                    {move || b.cols()}
                    {move || now.get().map(|m| view! { <i class="nowline" style:left=format!("{:.2}%", m as f64 / 14.4)></i> })}
                    {move || held.get().map(|h| { let class = if h > 11 { "tip right" } else { "tip" }; view! { <span class=class style:left=format!("{:.2}%", (h as f64 + 0.5) / 0.24)>{b.words(h)}</span> } })}
                </div>
                <div class="lab" aria-hidden="true">{[0, 6, 12, 18].map(|h| view! { <span>{move || hour_short(h)}</span> })}</div>
                {move || far().then(|| view! { <p class="hint">{w().day.times_are_the_homes}</p> })}
            </div>
        </Show>
    }
}

/// The bar of a day's hours: its counts, and the hour a person is on.
#[derive(Clone, Copy)]
pub(crate) struct HourBar {
    pub(crate) d: DayVideos,
    pub(crate) camera: Signal<Option<String>>,
    pub(crate) off_hours: Signal<Vec<usize>>,
    pub(crate) counts: Memo<[usize; 24]>,
    /// today: the minute now; a past day: none
    pub(crate) now: Memo<Option<usize>>,
    /// the chosen camera is offline: nothing is known of it since this hour
    pub(crate) off: Memo<Option<usize>>,
    /// the hour under the finger, or chosen with the arrows
    pub(crate) held: RwSignal<Option<usize>>,
    pub(crate) at: RwSignal<Option<usize>>,
    pub(crate) last: Memo<Option<usize>>,
}

impl HourBar {
    pub(crate) fn new(d: DayVideos, camera: Signal<Option<String>>, off_hours: Signal<Vec<usize>>) -> Self {
        let counts = Memo::new(move |_| {
            let mut c = [0usize; 24];
            d.all.with(|v| {
                v.iter()
                    .filter(|v| camera.with(|c| c.as_ref().is_none_or(|c| *c == v.p.camera)))
                    .for_each(|v| c[v.hour] += 1);
            });
            c
        });
        let now = Memo::new(move |_| {
            let (day, now) = (d.day.get(), d.ctx.now.get().max(now_ms()));
            d.is_today().then(|| ((now - day) / 60_000).clamp(0, 1439) as usize)
        });
        let off = Memo::new(move |_| {
            let id = camera.get()?;
            let seen = d.home.info.with(|s| {
                s.cameras
                    .iter()
                    .find(|c| c.id == id)
                    .filter(|c| !c.online)
                    .map(|c| c.seen)
            })?;
            let (day, tz) = (d.day.get(), d.tz());
            (d.is_today() && d.ctx.connected.get() && seen > 0).then(|| {
                if seen < day {
                    0
                } else {
                    clock(seen, &tz)[3] as usize + 1
                }
            })
        });
        let held = RwSignal::new(None::<usize>);
        let at = RwSignal::new(None::<usize>);
        Effect::new(move |_| {
            d.day.track();
            camera.track();
            at.set(None);
        });
        let last = Memo::new(move |_| counts.with(|c| (0..24).rev().find(|h| c[*h] > 0)));
        Self {
            d,
            camera,
            off_hours,
            counts,
            now,
            off,
            held,
            at,
            last,
        }
    }
}
