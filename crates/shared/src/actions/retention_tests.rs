//! Each store keeps what the setting says for it.

use domain::{Camera, Kind, Retention, StoragePlaces};
use storage::Store;

use crate::actions::retention::{apply_retention, Here};
use crate::actions::test_store::{camera, count, record, store};

/// One camera with the home's default places, one kept on the server only, one at home only.
fn cameras() -> [Camera; 3] {
    let only = |home, cloud| {
        Some(StoragePlaces {
            camera: false,
            home,
            cloud,
        })
    };
    [
        camera("both", None),
        camera("srv", only(false, true)),
        camera("home", only(true, false)),
    ]
}

/// A store with the same recordings of each camera, after it kept what the setting says for it `here`.
fn kept(name: &str, here: Here) -> Store {
    let now = crate::adapters::clock::now_ms();
    let st = store(name);
    for c in &cameras() {
        record(&st, &c.id, now);
    }
    let retention = Retention {
        home_days: 7,
        ..Default::default()
    };
    apply_retention(&st, "h", &retention, &cameras(), here);
    st
}

#[test]
fn the_home_keeps_its_days_of_what_it_keeps_and_pictures() {
    let home = kept("home", Here::Home);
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
        cameras().iter().all(|c| count(&home, &c.id, Kind::Picture) == 1),
        "pictures stay"
    );
}

#[test]
fn the_server_keeps_all_days_of_what_it_keeps() {
    let cloud = kept("cloud", Here::Cloud);
    assert_eq!(count(&cloud, "both", Kind::Chunk), 4, "no days limit on the server");
    assert_eq!(count(&cloud, "home", Kind::Chunk), 0, "not kept on the server");
    assert_eq!(count(&cloud, "home", Kind::Picture), 1);
}
