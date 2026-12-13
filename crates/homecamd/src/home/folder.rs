//! The home folder: a computer's browser camera may write its pieces into it itself, without
//! the agent. The agent takes those files in (index, cameras list, forwarding), every 30 s.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use proto::Ms;
use store::db::camera_name;

use super::Agent;
use crate::common::marks::{approved_key, is_deleted};
use crate::common::now_ms;

const EVERY: Duration = Duration::from_secs(30);

/// Take in what cameras wrote into the folder: the whole folder once, then the last two days.
pub fn take_in_loop(agent: Arc<Agent>) {
    tokio::spawn(async move {
        let mut since = None;
        loop {
            let a = agent.clone();
            match tokio::task::spawn_blocking(move || take_in(&a, since)).await {
                Ok((0, _)) | Err(_) => {}
                Ok((n, new_cameras)) => {
                    eprintln!("homecamd: {n} pieces written into the folder by cameras");
                    agent.forward.notify_one();
                    if new_cameras {
                        agent.announce_cameras().await;
                    }
                }
            }
            since = Some(now_ms() - 86_400_000);
            tokio::time::sleep(EVERY).await;
        }
    });
}

/// (pieces taken in, whether a camera is new). A camera that writes the folder is approved:
/// access to the folder is the permission.
fn take_in(agent: &Agent, since: Option<Ms>) -> (usize, bool) {
    let mut st = agent.store.lock().expect("store lock");
    let found = match st.scan(since) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("homecamd: reading the folder: {e}");
            return (0, false);
        }
    };
    let mut last: BTreeMap<String, Ms> = BTreeMap::new();
    let mut n = 0;
    for p in found.iter().filter(|p| p.site == agent.site) {
        // the owner deleted it, but the camera did not know yet
        if let Some(period) = p.period.as_deref().filter(|per| is_deleted(&st, &p.site, &p.camera, per)) {
            if let Err(e) = st.delete_period(&p.site, &p.camera, period) {
                eprintln!("homecamd: deleting {}/{period}: {e}", p.camera);
            }
            continue;
        }
        n += 1;
        let t = last.entry(p.camera.clone()).or_default();
        *t = (*t).max(p.t1);
    }
    let mut new_cameras = false;
    for (camera, t) in last {
        let current = st.camera(&agent.site, &camera).ok().flatten();
        new_cameras |= current.is_none();
        let name = current.as_ref().map(|c| c.name.clone()).or_else(|| camera_name(st.root(), &agent.site, &camera)).unwrap_or_else(|| camera.clone());
        let seen = current.map_or(t, |c| c.seen.max(t));
        let r = st.upsert_camera(&agent.site, &camera, &name, None, Some(seen)).and_then(|_| st.set(&approved_key(&camera), "1"));
        if let Err(e) = r {
            eprintln!("homecamd: camera {camera}: {e}");
        }
    }
    (n, new_cameras)
}
