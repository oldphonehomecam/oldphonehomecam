//! A camera's newest picture.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::homes::ctx::Ctx;
use crate::adapters::clock;
use crate::adapters::home_clock::DAY;
use crate::adapters::store::client::Client;
use crate::models::res::Res;
use crate::models::tile_picture::Pic;
use domain::{Camera, Ms, Piece};
use leptos::prelude::*;
use protocol::Query;

/// A camera's newest picture of the last day. The list has one a minute: first only where the
/// newest should be, and the whole day when it isn't there.
pub(crate) async fn newest_still(c: &Client, home_id: String, camera: &Camera) -> Res<Option<Piece>> {
    let now = clock::now_ms();
    let end = now + 60_000;
    let likely = if camera.online {
        (now - 5 * 60_000, end)
    } else {
        (camera.seen - 10 * 60_000, camera.seen + 60_000)
    };
    let day = (now - DAY, end);
    for (from, to) in [likely, day] {
        if from < day.0 {
            continue;
        }
        let v: Vec<Piece> = c
            .query(Query::Stills {
                home_id: home_id.clone(),
                camera: camera.id.clone(),
                from,
                to,
            })
            .await?;
        if let Some(p) = v.into_iter().max_by_key(|p| p.t0) {
            return Ok(Some(p));
        }
    }
    Ok(None)
}

pub(crate) fn is_quota_err(e: &str) -> bool {
    let l = e.to_lowercase();
    l.contains("limit reached") || l.contains("quota") || l.contains("egress") || l.contains("402")
}

/// A card's newest picture, a still or `moved` (its newest video's: hash, when); none when it didn't come.
pub(crate) async fn newest_picture(
    ctx: Ctx,
    c: &Client,
    home_id: String,
    camera: &Camera,
    moved: Option<(String, Ms)>,
) -> Option<Pic> {
    let newest = match newest_still(c, home_id, camera).await {
        Ok(still) => Ok(still
            .map(|s| (s.hash, s.t0))
            .into_iter()
            .chain(moved)
            .max_by_key(|x| x.1)),
        Err(e) => Err(e),
    };
    match newest {
        Ok(Some((hash, at))) => match ctx.pics.url_res(c, &hash).await {
            Ok(u) => {
                ctx.pics.replace_latest(&camera.id, &hash, &u, at);
                Some(Pic::Shown(u, at))
            }
            Err(e) if is_quota_err(&e) => {
                ctx.quota_hit.try_set(true);
                Some(Pic::Quota)
            }
            Err(_) => None,
        },
        Ok(None) => Some(Pic::Empty),
        Err(e) if is_quota_err(&e) => {
            ctx.quota_hit.try_set(true);
            Some(Pic::Quota)
        }
        Err(_) => None,
    }
}
