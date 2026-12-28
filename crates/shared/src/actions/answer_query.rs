//! A viewer's questions, answered from a store.

use protocol::Reason;
use std::sync::Mutex;

use storage::Store;

/// Answer a viewer's query from a store (`Homes` and `Fetch` are answered by the caller).
pub fn query(store: &Mutex<Store>, q: &protocol::Query) -> Result<serde_json::Value, Reason> {
    use domain::Kind;
    use protocol::Query;
    let st = store.lock().expect("store lock");
    Ok(match q {
        Query::Recordings {
            home_id,
            camera,
            from,
            to,
        } => serde_json::to_value(
            st.recordings()
                .list(home_id, camera, *from, *to)
                .map_err(Reason::failed)?,
        ),
        Query::Stills {
            home_id,
            camera,
            from,
            to,
        } => serde_json::to_value(
            st.pieces()
                .list(home_id, camera, Kind::Still, *from, *to)
                .map_err(Reason::failed)?,
        ),
        Query::Recaps {
            home_id,
            camera,
            from,
            to,
        } => {
            let mut v = st
                .pieces()
                .list(home_id, camera, Kind::Recap, *from, *to)
                .map_err(Reason::failed)?;
            v.extend(
                st.pieces()
                    .list(home_id, camera, Kind::RecapVideo, *from, *to)
                    .map_err(Reason::failed)?,
            );
            serde_json::to_value(v)
        }
        Query::RecordingPieces {
            home_id,
            camera,
            recording,
        } => serde_json::to_value(
            st.recordings()
                .video(home_id, camera, recording)
                .map_err(Reason::failed)?,
        ),
        Query::Homes | Query::Fetch { .. } | Query::Health { .. } | Query::DayRecap { .. } => {
            return Err(Reason::BadRequest)
        }
    }
    .expect("store types serialize"))
}
