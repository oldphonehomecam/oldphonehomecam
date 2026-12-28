//! New videos of the day: shown at once, or when the person says so.

use crate::actions::day::day_videos::DayVideos;
use crate::adapters::{cache, clock, page};
use crate::models::day_list::{Load, Vid};
use leptos::prelude::*;

/// A page scrolled no further than this is at its top, px.
pub(crate) const TOP: f64 = 60.0;

impl DayVideos {
    /// A list came. New videos would move every picture: they go in at once only where nobody is
    /// looking further down, or about to tap.
    pub(crate) fn arrived(self, v: Vec<Vid>) {
        let first = self.state.get_untracked() != Load::Ready || self.all.with_untracked(Vec::is_empty);
        let news = self.all.with_untracked(|had| {
            v.iter()
                .any(|n| !had.iter().any(|h| h.p.id == n.p.id && h.p.camera == n.p.camera))
        });
        let idle =
            page::window().scroll_y().unwrap_or(0.0) < TOP && clock::now_ms() - self.touched.get_value() > 10_000;
        if first || !news || idle {
            self.waiting.set(None);
            if self.all.with_untracked(|had| *had != v) {
                self.all.set(v);
            }
        } else {
            // what changed in those shown shows; what went, goes
            let shown: Vec<Vid> = self.all.with_untracked(|had| {
                v.iter()
                    .filter(|n| had.iter().any(|h| h.p.id == n.p.id && h.p.camera == n.p.camera))
                    .cloned()
                    .collect()
            });
            if self.all.with_untracked(|had| *had != shown) {
                self.all.set(shown);
            }
            self.waiting.set(Some(v));
        }
        self.state.set(Load::Ready);
    }

    /// Videos that came since, from `camera` or any, and wait to be shown.
    pub(crate) fn news(self, camera: Option<&str>) -> usize {
        let of = |v: &Vec<Vid>| v.iter().filter(|v| camera.is_none_or(|c| c == v.p.camera)).count();
        self.waiting
            .with(|w| w.as_ref().map_or(0, of))
            .saturating_sub(self.all.with(of))
    }

    pub(crate) fn show_news(self) {
        if let Some(v) = self.waiting.get_untracked() {
            self.waiting.set(None);
            self.all.set(v);
        }
    }

    /// A video was deleted here.
    pub(crate) fn gone(self, camera: &str, id: &str) {
        let not = |v: &mut Vec<Vid>| v.retain(|v| v.p.id != id || v.p.camera != camera);
        self.all.update(not);
        self.waiting.update(|w| {
            if let Some(w) = w {
                not(w);
            }
        });
        cache::put(
            &cache::videos_key(&self.home_id(), self.day.get_untracked()),
            &self.known(),
        );
    }
}
