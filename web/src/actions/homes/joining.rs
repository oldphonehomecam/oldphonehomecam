//! A camera that asks to join, and the owner's answer.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::homes::ctx::Ctx;
use crate::actions::homes::home_ctx::HomeCtx;
use crate::actions::layer::Layer;
use crate::actions::settings::camera_store::camera_ref;
use crate::actions::wording::reasons::reason;
use crate::adapters::clock;
use crate::adapters::page::{card_sel, focus_soon};
use crate::locales::{fill, w};
use crate::models::join_stage::JoinStage;
use leptos::prelude::*;
use leptos::task::spawn_local;
use protocol::Action;

/// A camera that asks to join, and the owner's answer.
#[derive(Clone, Copy)]
pub(crate) struct Joining {
    pub(crate) ctx: Ctx,
    pub(crate) home: HomeCtx,
    pub(crate) stage: RwSignal<JoinStage>,
    pub(crate) busy: RwSignal<bool>,
    pub(crate) err: RwSignal<String>,
    pub(crate) ask: Layer,
    pub(crate) name: Memo<String>,
    pub(crate) id: StoredValue<String>,
}

impl Joining {
    pub(crate) fn new(ctx: Ctx, home: HomeCtx, id: String) -> Self {
        let stage = RwSignal::new(JoinStage::Idle);
        let busy = RwSignal::new(false);
        let err = RwSignal::new(String::new());
        let ask = Layer::new().on_close(move || {
            stage.set(JoinStage::Idle);
            focus_soon(".ask .no");
        });
        let name = {
            let id = id.clone();
            Memo::new(move |was: Option<&String>| {
                home.info
                    .with(|s| s.cameras.iter().find(|c| c.id == id).map(|c| c.name.clone()))
                    .or_else(|| was.cloned())
                    .unwrap_or_default()
            })
        };
        Self {
            ctx,
            home,
            stage,
            busy,
            err,
            ask,
            name,
            id: StoredValue::new(id),
        }
    }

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
                    ctx.frame.say(
                        if add {
                            fill(w().tiles.added, &[("name", &name)])
                        } else {
                            fill(w().tiles.turned_away, &[("name", &name)])
                        },
                        false,
                    );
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

    /// Why it can't be answered now.
    pub(crate) fn blocked(self) -> Option<&'static str> {
        let Self { ctx, home, .. } = self;
        if ctx.is_read_only() {
            Some(w().tiles.this_account_cant_add_cameras)
        } else if home.fixed_from_here(ctx) {
            Some(w().tiles.you_can_add_it_at)
        } else {
            home.blocked(ctx).map(|lost| {
                if lost {
                    w().tiles.you_can_add_it_when
                } else {
                    w().tiles.you_can_add_it_when_2
                }
            })
        }
    }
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
