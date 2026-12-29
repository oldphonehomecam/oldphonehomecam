//! What needs a look with the home's computers.

use crate::actions::checks::problems::Look;
use crate::actions::wording::camera_states::ago_or_never;
use crate::actions::wording::lengths::gb;
use crate::locales::{fill, w};
use crate::models::problem::Lead;
use domain::ComputerHealth;

impl Look<'_> {
    /// One of the home's computers is off, and another does its work.
    pub(crate) fn spare_gone(&mut self, c: &ComputerHealth) {
        let at = format!("{}.", ago_or_never(self.ctx, c.seen, self.tz));
        if c.main {
            let who = self
                .h
                .computers
                .iter()
                .find(|c| c.in_charge)
                .map_or_else(|| w().health.another_one.to_string(), |c| c.name.clone());
            self.add(
                false,
                fill(w().health.the_main_computer_is_offline, &[("name", &c.name)]),
                fill(w().health.took_over, &[("at", &at), ("who", &who)]),
                w().camera_health.main_offline_todo,
                Lead::Nowhere,
            );
        } else {
            self.add(
                false,
                fill(w().health.the_spare_computer_is_offline, &[("name", &c.name)]),
                fill(w().health.spare_offline_detail, &[("at", &at)]),
                w().camera_health.spare_offline_todo,
                Lead::Nowhere,
            );
        }
    }

    /// The home computer's space, and its link to the cloud.
    pub(crate) fn space_and_link(&mut self) {
        let h = self.h;
        let d = &h.disk;
        if d.total > 0 && d.free < d.floor + d.total / 20 {
            let (what, more) = if d.free < d.floor {
                (w().health.the_home_computer_is_full, w().health.full_detail.to_string())
            } else {
                (
                    w().health.almost_full,
                    fill(w().camera_health.almost_full_detail, &[("size", &gb(d.free))]),
                )
            };
            self.add(
                false,
                what.into(),
                more,
                w().health.keep_videos_for_fewer_days,
                Lead::Kept,
            );
        }
        if h.cloud_linked == Some(false) {
            self.add(
                false,
                w().health.no_cloud_link.into(),
                w().health.no_cloud_link_detail.into(),
                w().camera_health.check_the_homes_internet,
                Lead::Nowhere,
            );
        } else if h.unsent > 500 {
            self.add(
                false,
                w().camera_health.still_sending_to_cloud.into(),
                w().camera_health.still_sending_detail.into(),
                "",
                Lead::Nowhere,
            );
        }
    }
}
