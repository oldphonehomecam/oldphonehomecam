//! The owner's answer to a camera that asks to join: let it in, or turn it away.

use crate::actions::homes::joining::Joining;
use crate::actions::settings::camera_store::camera_ref;
use crate::actions::state::ctx::Ctx;
use crate::actions::wording::reasons::reason;
use crate::adapters::clock;
use crate::adapters::page::{card_sel, focus_soon};
use crate::locales::{fill, w};
use crate::models::join_stage::JoinStage;
use leptos::prelude::*;
use leptos::task::spawn_local;
use protocol::Action;

impl Joining {
    /// Let it in, or turn it away.
    pub(crate) fn act(self, add: bool) {
        let Self {
            ctx,
            stage,
            busy,
            err,
            ask,
            ..
        } = self;
        let Some(c) = ctx.client.get_untracked() else { return };
        let (home_id, camera_id, name) = (
            self.home.info.with_untracked(|s| s.id.clone()),
            self.id.get_value(),
            self.name.get_untracked(),
        );
        busy.set(true);
        err.set(String::new());
        if add {
            stage.set(JoinStage::Adding);
        }
        spawn_local(async move {
            let camera = camera_ref(&c, &home_id, &camera_id);
            let r = c
                .act(if add {
                    Action::ApproveCamera { camera }
                } else {
                    Action::RemoveCamera { camera }
                })
                .await;
            match r {
                Ok(()) => {
                    ctx.frame.say(answered(add, &name), false);
                    if !add {
                        ask.close();
                        ctx.reload().await;
                        focus_soon("#page-title");
                        return;
                    }
                    wait_for_joined(ctx, camera_id).await;
                }
                Err(e) => {
                    busy.try_set(false);
                    if add {
                        stage.try_set(JoinStage::Idle);
                    }
                    err.try_set(fill(w().tiles.that_didnt_work_try_again, &[("value", &reason(&e))]));
                }
            }
        });
    }
}

/// What is said once the answer is taken: added, or turned away.
fn answered(add: bool, name: &str) -> String {
    let words = if add { w().tiles.added } else { w().tiles.turned_away };
    fill(words, &[("name", &name)])
}

/// The camera comes back on its next try: the list is read often until it's there.
pub(crate) async fn wait_for_joined(ctx: Ctx, camera_id: String) {
    ctx.joined.update(|j| {
        j.insert(camera_id.clone());
    });
    ctx.reload().await;
    focus_soon(card_sel(&camera_id));
    for _ in 0..60 {
        clock::sleep(2_000).await;
        ctx.reload().await;
        if ctx
            .homes
            .with_untracked(|v| v.iter().flat_map(|s| &s.cameras).any(|c| c.id == camera_id && c.online))
        {
            break;
        }
    }
    ctx.joined.update(|j| {
        j.remove(&camera_id);
    });
}
