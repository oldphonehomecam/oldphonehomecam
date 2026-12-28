//! Settings meet, and the newest wins.

use domain::Kind;
use protocol::computer::Change;

use crate::adapters::sqlite::other_computers_tests::{put, store};
use crate::adapters::sqlite::store::Store;

/// Everything new on either side reaches the other.
fn meet(a: &Store, b: &Store) {
    for _ in 0..2 {
        let since = |s: &Store| s.changes().since("home", 0).unwrap().0;
        let (from_a, from_b) = (since(a), since(b));
        for c in from_a {
            b.changes().apply("home", &c).unwrap();
        }
        for c in from_b {
            a.changes().apply("home", &c).unwrap();
        }
    }
}

#[test]
fn a_home_from_before_shares_what_a_new_version_does() {
    let s = store("older");
    s.changes().track().unwrap();
    // as an older version made it, sharing less
    s.db.execute_batch(
        "DROP TRIGGER kv_new; CREATE TRIGGER kv_new AFTER INSERT ON kv WHEN NEW.key IN ('owner') BEGIN SELECT 1; END;",
    )
    .unwrap();
    s.changes().track().unwrap();
    s.settings().set("home_hour12", "1").unwrap();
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
    let (a, b) = (store("a"), store("b"));
    a.settings().set("owner", "hash").unwrap();
    a.settings().set("viewer:x", "not shared").unwrap();
    a.cameras().upsert("home", "k-1", "Porch", None, Some(5)).unwrap();
    a.changes().track().unwrap();
    b.changes().track().unwrap();
    meet(&a, &b);
    assert_eq!(
        (
            b.settings().get("owner").unwrap().as_deref(),
            b.settings().get("viewer:x").unwrap()
        ),
        (Some("hash"), None)
    );
    assert_eq!(b.cameras().list("home").unwrap()[0].name, "Porch");

    // cut off from each other, both change: the later one stays on both
    a.settings().set("retention", "from a").unwrap();
    a.cameras().upsert("home", "k-1", "Door", None, None).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(5));
    b.settings().set("retention", "from b").unwrap();
    b.settings().set("camera_ok:k-2", "1").unwrap();
    b.settings().delete("owner").unwrap();
    meet(&a, &b);
    for s in [&a, &b] {
        assert_eq!(s.settings().get("retention").unwrap().as_deref(), Some("from b"));
        assert_eq!(s.settings().get("camera_ok:k-2").unwrap().as_deref(), Some("1"));
        assert_eq!(s.settings().get("owner").unwrap(), None, "a delete is a change too");
        assert_eq!(s.cameras().list("home").unwrap()[0].name, "Door");
    }
    // seen again and again, a camera isn't a change
    let n = a.changes().since("home", 0).unwrap().1;
    a.cameras().upsert("home", "k-1", "Door", None, Some(99)).unwrap();
    a.settings().set("retention", "from b").unwrap();
    assert_eq!(a.changes().since("home", n).unwrap(), (vec![], n));
    a.cameras().remove("home", "k-1").unwrap();
    meet(&a, &b);
    assert_eq!(b.cameras().list("home").unwrap(), []);
    // one that had a home of its own joins this one: nothing of its settings comes along
    let c = store("c");
    c.changes().track().unwrap();
    c.settings().set("owner", "its own").unwrap();
    c.settings().delete("owner").unwrap();
    c.settings().set("retention", "its own").unwrap();
    put(&c, Kind::Chunk, 1, b"stays");
    c.changes().start_over().unwrap();
    meet(&a, &c);
    assert_eq!(
        (
            a.settings().get("retention").unwrap().as_deref(),
            c.settings().get("retention").unwrap().as_deref()
        ),
        (Some("from b"), Some("from b"))
    );
    assert_eq!(c.pieces().span("home", None, Kind::Chunk).unwrap(), (Some(1), Some(1)));
    // only what is shared, whatever another computer sends
    let apply = |key: &str, value: &str| {
        let change = Change {
            key: key.into(),
            at: i64::MAX,
            value: Some(value.into()),
        };
        a.changes().apply("home", &change).unwrap()
    };
    assert!(!apply("k:viewer:x", "no"));
    assert!(!apply("c:other/k-1", "{}"));
}
