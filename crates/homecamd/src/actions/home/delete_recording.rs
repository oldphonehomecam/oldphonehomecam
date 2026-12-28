//! A recording the owner deleted, dropped here and passed on.

use protocol::{Msg, Reason};
use shared::{deletes, home_time, recap_marks};

use crate::actions::state::this_computer::ThisComputer;
use crate::adapters::cloud::connect::LinkOut;
use crate::adapters::http::connection::Out;

impl ThisComputer {
    /// The owner deleted a recording (here, or on the server: `to_cloud` false): drop it, and pass
    /// the delete on to the server and to the camera, once.
    pub(crate) async fn forget(&self, camera: &str, recording: &str, to_cloud: bool) -> Result<(), Reason> {
        let fresh = {
            let tz = home_time::zone(&self.home_tz());
            let mut st = self.store.lock().expect("store lock");
            // that day's recap is built again without it
            if !deletes::is_deleted(&st, &self.home_id, camera, recording) {
                if let Ok(Some(p)) = st.recording(&self.home_id, camera, recording) {
                    if let Err(e) = recap_marks::forget(&mut st, camera, p.start, &tz) {
                        eprintln!("homecamd: recap of {camera}: {e}");
                    }
                }
            }
            deletes::drop_deleted(&mut st, &self.home_id, camera, recording).map_err(Reason::failed)?
        };
        if fresh {
            let m = Msg::Forget {
                camera: camera.into(),
                recording: recording.into(),
            }
            .to_json();
            if to_cloud {
                self.to_cloud(LinkOut::Text(m.clone())).await;
            }
            let tx = self.cameras.lock().expect("cameras lock").get(camera).cloned();
            if let Some(tx) = tx {
                let _ = tx.send(Out::Text(m)).await;
            }
        }
        Ok(())
    }

    /// The deletes of the last days, of one camera or all, as messages to send on a (re)connect.
    pub(crate) fn recent_forgets(&self, camera: Option<&str>) -> Vec<String> {
        let all = deletes::recent_deletes(&mut self.store.lock().expect("store lock"), &self.home_id);
        all.into_iter()
            .filter(|(id, _)| camera.is_none_or(|c| c == id))
            .map(|(camera, recording)| Msg::Forget { camera, recording }.to_json())
            .collect()
    }
}
