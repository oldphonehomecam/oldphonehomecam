//! Settings meet, and the newest wins.

use domain::Kind;
use protocol::computer::Change;

use crate::adapters::sqlite::other_computers_tests::{put, store};
use crate::adapters::sqlite::store::Store;

/// Everything new on either side reaches the other.
fn meet(a: &mut Store, b: &mut Store) {
    for _ in 0..2 {
        let (from_a, from_b) = (a.changes("home", 0).unwrap().0, b.changes("home", 0).unwrap().0);
        for c in from_a {
            b.apply("home", &c).unwrap();
        }
        for c in from_b {
            a.apply("home", &c).unwrap();
        }
    }
}

#[test]
fn a_home_from_before_shares_what_a_new_version_does() {
    let mut s = store("older");
    s.track().unwrap();
    // as an older version made it, sharing less
    s.db.execute_batch(
        "DROP TRIGGER kv_new; CREATE TRIGGER kv_new AFTER INSERT ON kv WHEN NEW.key IN ('owner') BEGIN SELECT 1; END;",
    )
    .unwrap();
    s.track().unwrap();
    s.set("home_hour12", "1").unwrap();
    let noted: i64 =
        s.db.query_row(
            "SELECT COUNT(*) FROM changed WHERE key = 'k:home_hour12' AND at > 1",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(noted, 1);
}

#[test]
fn settings_changed_on_either_side_meet_and_the_newest_wins() {
    let (mut a, mut b) = (store("a"), store("b"));
    a.set("owner", "hash").unwrap();
    a.set("viewer:x", "not shared").unwrap();
    a.upsert_camera("home", "k-1", "Porch", None, Some(5)).unwrap();
    a.track().unwrap();
    b.track().unwrap();
    meet(&mut a, &mut b);
    assert_eq!(
        (b.get("owner").unwrap().as_deref(), b.get("viewer:x").unwrap()),
        (Some("hash"), None)
    );
    assert_eq!(b.cameras("home").unwrap()[0].name, "Porch");

    // cut off from each other, both change: the later one stays on both
    a.set("retention", "from a").unwrap();
    a.upsert_camera("home", "k-1", "Door", None, None).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(5));
    b.set("retention", "from b").unwrap();
    b.set("camera_ok:k-2", "1").unwrap();
    b.delete_key("owner").unwrap();
    meet(&mut a, &mut b);
    for s in [&a, &b] {
        assert_eq!(s.get("retention").unwrap().as_deref(), Some("from b"));
        assert_eq!(s.get("camera_ok:k-2").unwrap().as_deref(), Some("1"));
        assert_eq!(s.get("owner").unwrap(), None, "a delete is a change too");
        assert_eq!(s.cameras("home").unwrap()[0].name, "Door");
    }
    // seen again and again, a camera isn't a change
    let n = a.changes("home", 0).unwrap().1;
    a.upsert_camera("home", "k-1", "Door", None, Some(99)).unwrap();
    a.set("retention", "from b").unwrap();
    assert_eq!(a.changes("home", n).unwrap(), (vec![], n));
    a.remove_camera("home", "k-1").unwrap();
    meet(&mut a, &mut b);
    assert_eq!(b.cameras("home").unwrap(), []);
    // one that had a home of its own joins this one: nothing of its settings comes along
    let mut c = store("c");
    c.track().unwrap();
    c.set("owner", "its own").unwrap();
    c.delete_key("owner").unwrap();
    c.set("retention", "its own").unwrap();
    put(&mut c, Kind::Chunk, 1, b"stays");
    c.start_over().unwrap();
    meet(&mut a, &mut c);
    assert_eq!(
        (
            a.get("retention").unwrap().as_deref(),
            c.get("retention").unwrap().as_deref()
        ),
        (Some("from b"), Some("from b"))
    );
    assert_eq!(c.span("home", None, Kind::Chunk).unwrap(), (Some(1), Some(1)));
    // only what is shared, whatever another computer sends
    assert!(!a
        .apply(
            "home",
            &Change {
                key: "k:viewer:x".into(),
                at: i64::MAX,
                value: Some("no".into())
            }
        )
        .unwrap());
    assert!(!a
        .apply(
            "home",
            &Change {
                key: "c:other/k-1".into(),
                at: i64::MAX,
                value: Some("{}".into())
            }
        )
        .unwrap());
}
