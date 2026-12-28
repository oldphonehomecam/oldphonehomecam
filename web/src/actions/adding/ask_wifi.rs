//! Asks the home computer about Wi-Fi cameras.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::state::ctx::Ctx;
use crate::actions::wording::reasons::reason;
use crate::locales::{fill, w};
use crate::models::failure::Failure;
use crate::models::res::Res;
use crate::models::wifi_step::WifiStep;
use domain::{WifiLogin, WifiLook, WifiTrouble};
use leptos::prelude::*;
use leptos::task::spawn_local;
use protocol::WifiAct;
use serde::de::DeserializeOwned;

pub(crate) async fn ask_wifi<T: DeserializeOwned>(ctx: Ctx, what: WifiAct) -> Res<T> {
    let c = ctx.client.get_untracked().ok_or(Failure::Unreachable)?;
    c.wifi(what).await
}

/// Why there's no video, and what to do.
pub(crate) fn trouble_words(t: WifiTrouble) -> &'static str {
    match t {
        WifiTrouble::Login => w().wifi.the_camera_refused_this_account,
        WifiTrouble::Away => w().wifi.nothing_answers_at_this_address,
        WifiTrouble::NoVideo => w().wifi.the_camera_answers_but_gives,
    }
}

/// Look at what the camera at `address` sees: on to the names, or `answer` why not.
pub(crate) fn look_at(
    ctx: Ctx,
    go: Callback<WifiStep>,
    address: String,
    name: String,
    login: WifiLogin,
    answer: Callback<String>,
) {
    spawn_local(async move {
        let look = ask_wifi::<WifiLook>(
            ctx,
            WifiAct::Look {
                address,
                login: login.clone(),
            },
        )
        .await;
        answer.run(match look {
            Ok(WifiLook {
                mut views,
                trouble: None,
            }) if !views.is_empty() => {
                if let [one] = &mut views[..] {
                    one.name = name;
                }
                go.run(WifiStep::Name { views, login });
                return;
            }
            Ok(l) => fill(
                w().wifi.error,
                &[("error", &trouble_words(l.trouble.unwrap_or(WifiTrouble::NoVideo)))],
            ),
            Err(e) => fill(w().wifi.couldnt_connect, &[("value", &reason(&e))]),
        });
    });
}
