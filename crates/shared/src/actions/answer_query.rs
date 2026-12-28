//! A viewer's questions, answered from a store.

use std::sync::Mutex;

use storage::Store;

/// Answer a viewer's query from a store (`Homes` and `Fetch` are answered by the caller).
pub fn query(store: &Mutex<Store>, q: &protocol::Query) -> Result<serde_json::Value, String> {
    use domain::Kind;
    use protocol::Query;
    let st = store.lock().expect("store lock");
    let e = |e: storage::Error| e.to_string();
    Ok(match q {
        Query::Recordings {
            home_id,
            camera,
            from,
            to,
        } => serde_json::to_value(st.recordings(home_id, camera, *from, *to).map_err(e)?),
        Query::Stills {
            home_id,
            camera,
            from,
            to,
        } => serde_json::to_value(st.pieces(home_id, camera, Kind::Still, *from, *to).map_err(e)?),
        Query::Recaps {
            home_id,
            camera,
            from,
            to,
        } => {
            let mut v = st.pieces(home_id, camera, Kind::Recap, *from, *to).map_err(e)?;
            v.extend(st.pieces(home_id, camera, Kind::RecapVideo, *from, *to).map_err(e)?);
            serde_json::to_value(v)
        }
        Query::RecordingPieces {
            home_id,
            camera,
            recording,
        } => serde_json::to_value(st.recording_video(home_id, camera, recording).map_err(e)?),
        Query::Homes | Query::Fetch { .. } | Query::Health { .. } | Query::DayRecap { .. } => {
            return Err("not answered here".into())
        }
    }
    .expect("store types serialize"))
}
