//! A store for tests: of its own, with old and new recordings of the cameras asked for.

use domain::{Camera, CameraSettings, Kind, Piece, StoragePlaces};
use storage::Store;

/// An empty store of its own.
pub(crate) fn store(name: &str) -> Store {
    let d = std::env::temp_dir().join(format!("homecamd-keep-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    Store::open(&d).unwrap()
}

/// Two old and two new chunks plus a picture for `camera`; the first chunk forwarded.
pub(crate) fn record(st: &Store, camera: &str, now: i64) {
    let day = 86_400_000;
    for (n, t) in [now - 10 * day, now - 9 * day, now - 1000, now].into_iter().enumerate() {
        let bytes = format!("{camera}{n}");
        let p = Piece::new(
            "h",
            camera,
            Kind::Chunk,
            t,
            t + 2000,
            Some("p1"),
            n as u32,
            bytes.as_bytes(),
        );
        st.pieces().put(&p, bytes.as_bytes()).unwrap();
        if n == 0 {
            st.forwarding().sent(std::slice::from_ref(&p.hash)).unwrap();
        }
    }
    let t = now - 10 * day;
    let picture = Piece::new("h", camera, Kind::Picture, t, t, Some("p1"), 0, camera.as_bytes());
    st.pieces().put(&picture, camera.as_bytes()).unwrap();
}

/// How many pieces of `kind` the store has of `camera`.
pub(crate) fn count(st: &Store, camera: &str, kind: Kind) -> usize {
    st.pieces().list("h", camera, kind, 0, i64::MAX).unwrap().len()
}

/// A camera kept in `places`, or where the home says.
pub(crate) fn camera(id: &str, places: Option<StoragePlaces>) -> Camera {
    Camera {
        id: id.into(),
        name: id.into(),
        settings: CameraSettings {
            places,
            ..Default::default()
        },
        seen: 0,
        online: false,
        pending: false,
        talks: false,
        recognises: false,
    }
}
