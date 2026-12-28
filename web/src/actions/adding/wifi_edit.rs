//! Changes a Wi-Fi camera's login.

use crate::actions::adding::ask_wifi::{ask_wifi, trouble_words};
use crate::actions::homes::ctx::Ctx;
use crate::actions::wording::reasons::reason;
use crate::locales::{fill, w};
use domain::{Camera, WifiCamera, WifiLogin, WifiLook, WifiTrouble};
use leptos::prelude::*;
use leptos::task::spawn_local;
use protocol::WifiAct;

/// A Wi-Fi camera's login, being changed.
#[derive(Clone, Copy)]
pub(crate) struct WifiEdit {
    pub(crate) ctx: Ctx,
    pub(crate) camera: Memo<Option<Camera>>,
    pub(crate) this: RwSignal<Option<WifiCamera>>,
    pub(crate) open: RwSignal<bool>,
    pub(crate) saved: RwSignal<bool>,
}

impl WifiEdit {
    pub(crate) fn load(self) {
        let Self { ctx, this, .. } = self;
        let Some(id) = self.camera.with_untracked(|c| c.as_ref().map(|c| c.id.clone())) else {
            return;
        };
        spawn_local(async move {
            if let Ok(all) = ask_wifi::<Vec<WifiCamera>>(ctx, WifiAct::List).await {
                this.try_set(all.into_iter().find(|w| w.camera == id));
            }
        });
    }

    /// Save a login that works; `answer` why it doesn't.
    pub(crate) fn change(self, wifi: WifiCamera, login: WifiLogin, answer: Callback<String>) {
        let Self {
            ctx,
            camera,
            open,
            saved,
            ..
        } = self;
        spawn_local(async move {
            let look = ask_wifi::<WifiLook>(
                ctx,
                WifiAct::Look {
                    address: wifi.view.clone(),
                    login: login.clone(),
                },
            )
            .await;
            let done = match look {
                Ok(WifiLook { views, trouble: None }) if !views.is_empty() => {
                    let name = camera
                        .with_untracked(|c| c.as_ref().map(|c| c.name.clone()))
                        .unwrap_or_default();
                    ask_wifi::<String>(
                        ctx,
                        WifiAct::Add {
                            view: wifi.view,
                            small: None,
                            size: views[0].size,
                            login,
                            name,
                            camera: Some(wifi.camera),
                        },
                    )
                    .await
                }
                Ok(l) => {
                    return answer.run(fill(
                        w().wifi.error,
                        &[("error", &trouble_words(l.trouble.unwrap_or(WifiTrouble::NoVideo)))],
                    ));
                }
                Err(e) => Err(e),
            };
            match done {
                Ok(_) => {
                    saved.try_set(true);
                    open.try_set(false);
                    self.load();
                }
                Err(e) => answer.run(fill(w().wifi.couldnt_save, &[("value", &reason(&e))])),
            }
        });
    }
}
