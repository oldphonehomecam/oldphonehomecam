//! Each store keeps what the setting says for it.

use domain::{Camera, Retention};
use domain::{CameraSettings, Kind, Piece, StoragePlaces};
use storage::Store;

use crate::actions::retention::{apply_retention, Here};

pub(crate) fn store(name: &str) -> Store {
    let d = std::env::temp_dir().join(format!("homecamd-keep-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    Store::open(&d).unwrap()
}

/// Two old and two new chunks plus a picture for `camera`; the first chunk forwarded.
pub(crate) fn record(st: &mut Store, camera: &str, now: i64) {
    let day = 86_400_000;
    let mut first = true;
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
        st.put(&p, bytes.as_bytes()).unwrap();
        if first {
            st.mark_forwarded(std::slice::from_ref(&p.hash)).unwrap();
            first = false;
        }
    }
    st.put(
        &Piece::new(
            "h",
            camera,
            Kind::Picture,
            now - 10 * day,
            now - 10 * day,
            Some("p1"),
            0,
            camera.as_bytes(),
        ),
        camera.as_bytes(),
    )
    .unwrap();
}

pub(crate) fn count(st: &Store, camera: &str, kind: Kind) -> usize {
    st.pieces("h", camera, kind, 0, i64::MAX).unwrap().len()
}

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

#[test]
fn each_store_keeps_what_the_setting_says() {
    let now = crate::adapters::clock::now_ms();
    let cloud_only = Some(StoragePlaces {
        camera: false,
        home: false,
        cloud: true,
    });
    let home_only = Some(StoragePlaces {
        camera: false,
        home: true,
        cloud: false,
    });
    let cameras = [
        camera("both", None),
        camera("srv", cloud_only),
        camera("home", home_only),
    ];
    let retention = Retention {
        home_days: 7,
        ..Default::default()
    };

    let mut home = store("home");
    for c in &cameras {
        record(&mut home, &c.id, now);
    }
    apply_retention(&mut home, "h", &retention, &cameras, Here::Home);
    assert_eq!(
        count(&home, "both", Kind::Chunk),
        2,
        "the 7-day limit drops the two old ones"
    );
    assert_eq!(
        count(&home, "srv", Kind::Chunk),
        3,
        "not kept at home: only what the server has goes"
    );
    assert_eq!(count(&home, "home", Kind::Chunk), 2);
    assert!(
        cameras.iter().all(|c| count(&home, &c.id, Kind::Picture) == 1),
        "pictures stay"
    );

    let mut cloud = store("cloud");
    for c in &cameras {
        record(&mut cloud, &c.id, now);
    }
    apply_retention(&mut cloud, "h", &retention, &cameras, Here::Cloud);
    assert_eq!(count(&cloud, "both", Kind::Chunk), 4, "no days limit on the server");
    assert_eq!(count(&cloud, "home", Kind::Chunk), 0, "not kept on the server");
    assert_eq!(count(&cloud, "home", Kind::Picture), 1);
}
