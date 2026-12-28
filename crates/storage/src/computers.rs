//! A home with several computers (docs/ARCHITECTURE.md, Several home computers): what each other
//! computer still lacks of this store, and when each setting last changed, so that they end up
//! with the same recordings and settings. SQLite triggers keep both, whichever program of the home
//! writes (the home computer, the recaps). Nothing is kept while the home has one computer.

use domain::{CameraSettings, Ms, Piece};
use protocol::computer::Change;
use rusqlite::{params, OptionalExtension};

use crate::db::{row_piece, Result, Store, PIECE_COLS};

/// The settings every computer of a home has alike: whole keys, and prefixes.
const SHARED: [&str; 6] = ["owner", "home_name", "home_tz", "home_hour12", "retention", "main"];
const SHARED_PREFIXES: [&str; 6] = ["camera_ok:", "removed:", "deleted:", "lan_login:", "recap:", "computer:"];

/// The time now in SQL, UTC ms.
const NOW: &str = "CAST(unixepoch('subsec') * 1000 AS INTEGER)";

pub fn shared(key: &str) -> bool {
    SHARED.contains(&key) || SHARED_PREFIXES.iter().any(|p| key.starts_with(p))
}

/// [`shared`], in SQL, of `row`.key.
fn shared_sql(row: &str) -> String {
    let whole = SHARED.map(|k| format!("'{k}'")).join(",");
    let prefixes = SHARED_PREFIXES.map(|p| format!("substr({row}.key, 1, {}) = '{p}'", p.len())).join(" OR ");
    format!("({row}.key IN ({whole}) OR {prefixes})")
}

/// Note a change of `key` (an SQL expression) now; `gone`: 1 for a deleted one.
fn note(key: &str, gone: u8) -> String {
    format!(
        "INSERT INTO changed (key, at, gone, n) VALUES ({key}, {NOW}, {gone}, (SELECT coalesce(max(n), 0) + 1 FROM changed))
         ON CONFLICT (key) DO UPDATE SET at = max(excluded.at, changed.at + 1), gone = excluded.gone, n = excluded.n;"
    )
}

impl Store {
    /// Start keeping what other computers need. Safe to call again.
    pub fn track(&mut self) -> Result<()> {
        let (new, old) = (shared_sql("NEW"), shared_sql("OLD"));
        let (set, del) = (note("'k:' || NEW.key", 0), note("'k:' || OLD.key", 1));
        let (camera_set, camera_del) = (note("'c:' || NEW.home_id || '/' || NEW.id", 0), note("'c:' || OLD.home_id || '/' || OLD.id", 1));
        let tx = self.db.transaction()?;
        // the kv ones are made anew: they name what's shared, and a new version may share more
        tx.execute_batch(&format!(
            "CREATE TABLE IF NOT EXISTS changed (key TEXT PRIMARY KEY, at INTEGER NOT NULL, gone INTEGER NOT NULL, n INTEGER NOT NULL);
             CREATE INDEX IF NOT EXISTS changed_n ON changed (n);
             CREATE TABLE IF NOT EXISTS computers (id TEXT PRIMARY KEY);
             CREATE TABLE IF NOT EXISTS to_computer (n INTEGER PRIMARY KEY AUTOINCREMENT, computer TEXT NOT NULL, hash TEXT NOT NULL, UNIQUE (computer, hash));
             CREATE INDEX IF NOT EXISTS to_computer_next ON to_computer (computer, n);
             CREATE INDEX IF NOT EXISTS to_computer_hash ON to_computer (hash);
             DROP TRIGGER IF EXISTS kv_new;
             CREATE TRIGGER kv_new AFTER INSERT ON kv WHEN {new} BEGIN {set} END;
             DROP TRIGGER IF EXISTS kv_set;
             CREATE TRIGGER kv_set AFTER UPDATE ON kv WHEN NEW.value IS NOT OLD.value AND {new} BEGIN {set} END;
             DROP TRIGGER IF EXISTS kv_del;
             CREATE TRIGGER kv_del AFTER DELETE ON kv WHEN {old} BEGIN {del} END;
             CREATE TRIGGER IF NOT EXISTS camera_new AFTER INSERT ON cameras BEGIN {camera_set} END;
             CREATE TRIGGER IF NOT EXISTS camera_set AFTER UPDATE ON cameras WHEN NEW.name IS NOT OLD.name OR NEW.settings IS NOT OLD.settings BEGIN {camera_set} END;
             CREATE TRIGGER IF NOT EXISTS camera_del AFTER DELETE ON cameras BEGIN {camera_del} END;
             CREATE TRIGGER IF NOT EXISTS piece_new AFTER INSERT ON pieces BEGIN INSERT OR IGNORE INTO to_computer (computer, hash) SELECT id, NEW.hash FROM computers; END;
             CREATE TRIGGER IF NOT EXISTS piece_del AFTER DELETE ON pieces BEGIN DELETE FROM to_computer WHERE hash = OLD.hash; END;"
        ))?;
        // what was there before counts as old: whatever changed anywhere since wins
        tx.execute_batch(&format!(
            "INSERT OR IGNORE INTO changed (key, at, gone, n) SELECT 'k:' || kv.key, 1, 0, 1 FROM kv WHERE {};
             INSERT OR IGNORE INTO changed (key, at, gone, n) SELECT 'c:' || home_id || '/' || id, 1, 0, 1 FROM cameras;",
            shared_sql("kv")
        ))?;
        tx.commit()?;
        Ok(())
    }

    /// Joining a home: its settings are this store's from now on. What was set here before goes,
    /// and so does that it was ever set or deleted, or it would count as newer there. Recordings
    /// stay.
    pub fn start_over(&mut self) -> Result<()> {
        self.track()?;
        let tx = self.db.transaction()?;
        tx.execute_batch(&format!("DELETE FROM kv WHERE {}; DELETE FROM cameras; DELETE FROM computers; DELETE FROM to_computer; DELETE FROM changed;", shared_sql("kv")))?;
        tx.commit()?;
        Ok(())
    }

    /// Another computer of the home is in: it gets everything this store has, the newest first.
    pub fn add_computer(&mut self, id: &str) -> Result<()> {
        let tx = self.db.transaction()?;
        if tx.execute("INSERT OR IGNORE INTO computers (id) VALUES (?1)", [id])? > 0 {
            // the last one in goes first: small things (what happened, pictures) before video
            tx.execute("INSERT OR IGNORE INTO to_computer (computer, hash) SELECT ?1, hash FROM pieces ORDER BY kind NOT IN ('chunk', 'init', 'recap_video'), t0", [id])?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn remove_computer(&mut self, id: &str) -> Result<()> {
        self.db.execute("DELETE FROM computers WHERE id = ?1", [id])?;
        self.db.execute("DELETE FROM to_computer WHERE computer = ?1", [id])?;
        Ok(())
    }

    /// The computers whose needs are kept ([`Store::add_computer`]); none before [`Store::track`].
    pub fn computers(&self) -> Result<Vec<String>> {
        if self.db.query_row("SELECT 1 FROM sqlite_master WHERE name = 'computers'", [], |_| Ok(())).optional()?.is_none() {
            return Ok(vec![]);
        }
        let mut st = self.db.prepare("SELECT id FROM computers")?;
        let rows = st.query_map([], |r| r.get(0))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// The next pieces another computer lacks, and which of them the server has.
    pub fn for_computer(&self, id: &str, limit: usize) -> Result<Vec<(Piece, bool)>> {
        let mut st = self
            .db
            .prepare(&format!("SELECT {PIECE_COLS}, forwarded FROM pieces JOIN (SELECT n, hash AS h FROM to_computer WHERE computer = ?1 ORDER BY n DESC LIMIT ?2) ON h = hash ORDER BY n DESC"))?;
        let rows = st.query_map(params![id, limit as i64], |r| Ok((row_piece(r)?, r.get("forwarded")?)))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// How many pieces another computer lacks.
    pub fn computer_lacks(&self, id: &str) -> Result<u64> {
        Ok(self.db.query_row("SELECT count(*) FROM to_computer WHERE computer = ?1", [id], |r| r.get::<_, i64>(0))? as u64)
    }

    /// That computer has these: it said so, or sent them.
    pub fn computer_has(&mut self, id: &str, hashes: &[String]) -> Result<()> {
        let tx = self.db.transaction()?;
        for h in hashes {
            tx.execute("DELETE FROM to_computer WHERE computer = ?1 AND hash = ?2", [id, h])?;
        }
        tx.commit()?;
        Ok(())
    }

    /// The settings changed after change number `after`, and the last number.
    pub fn changes(&self, home_id: &str, after: i64) -> Result<(Vec<Change>, i64)> {
        let mut st = self.db.prepare("SELECT key, at, gone, n FROM changed WHERE n > ?1 ORDER BY n")?;
        let rows = st.query_map([after], |r| Ok((r.get::<_, String>(0)?, r.get(1)?, r.get::<_, bool>(2)?, r.get(3)?)))?.collect::<rusqlite::Result<Vec<(String, Ms, bool, i64)>>>()?;
        let last = rows.iter().map(|r| r.3).max().unwrap_or(after);
        let mut out = vec![];
        for (key, at, gone, _) in rows {
            let value = match key.split_once(':') {
                _ if gone => None,
                Some(("k", k)) => self.get(k)?,
                Some(("c", c)) => match c.split_once('/').filter(|(s, _)| *s == home_id) {
                    Some((_, id)) => self.camera(home_id, id)?.map(|c| serde_json::json!({ "name": c.name, "settings": c.settings }).to_string()),
                    None => continue,
                },
                _ => continue,
            };
            // gone meanwhile: that is a change of its own, which follows
            if value.is_some() || gone {
                out.push(Change { key, at, value });
            }
        }
        Ok((out, last))
    }

    /// Would this change from another computer be new here (made later than what this store has)?
    pub fn is_newer(&self, c: &Change) -> Result<bool> {
        let known = match c.key.split_once(':') {
            Some(("k", k)) => shared(k),
            Some(("c", _)) => true,
            _ => false,
        };
        let have: Option<Ms> = self.db.query_row("SELECT at FROM changed WHERE key = ?1", [&c.key], |r| r.get(0)).optional()?;
        Ok(known && have.is_none_or(|at| c.at > at))
    }

    /// Take a change made on another computer, if it is newer.
    pub fn apply(&mut self, home_id: &str, c: &Change) -> Result<bool> {
        if !self.is_newer(c)? {
            return Ok(false);
        }
        match (c.key.split_once(':'), &c.value) {
            (Some(("k", k)), Some(v)) => self.set(k, v)?,
            (Some(("k", k)), None) => self.delete_key(k)?,
            (Some(("c", camera)), v) => {
                let Some((_, id)) = camera.split_once('/').filter(|(s, id)| *s == home_id && crate::db::safe_id(id)) else { return Ok(false) };
                match v.as_deref().and_then(|v| serde_json::from_str::<serde_json::Value>(v).ok()) {
                    Some(v) => {
                        let settings: CameraSettings = serde_json::from_value(v["settings"].clone()).unwrap_or_default();
                        self.upsert_camera(home_id, id, v["name"].as_str().unwrap_or("Camera"), Some(&settings), None)?;
                    }
                    None => self.remove_camera(home_id, id)?,
                }
            }
            _ => return Ok(false),
        }
        self.changed_at(c)?;
        Ok(true)
    }

    /// This store has that change now, made when it was made there.
    pub fn changed_at(&mut self, c: &Change) -> Result<()> {
        self.db.execute(
            "INSERT INTO changed (key, at, gone, n) VALUES (?1, ?2, ?3, (SELECT coalesce(max(n), 0) + 1 FROM changed))
             ON CONFLICT (key) DO UPDATE SET at = excluded.at, gone = excluded.gone, n = excluded.n",
            params![c.key, c.at, c.value.is_none()],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use domain::Kind;

    fn store(name: &str) -> Store {
        let d = std::env::temp_dir().join(format!("store-computers-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        Store::open(&d).unwrap()
    }

    fn put(s: &mut Store, kind: Kind, t0: Ms, bytes: &[u8]) -> String {
        let p = Piece::new("home", "camera", kind, t0, t0 + 1, None, 0, bytes);
        s.put(&p, bytes).unwrap();
        p.hash
    }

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
    fn a_new_computer_gets_everything_newest_first_and_then_what_comes() {
        let mut s = store("queue");
        let old = put(&mut s, Kind::Chunk, 1000, b"old");
        let new = put(&mut s, Kind::Chunk, 9000, b"new");
        let pic = put(&mut s, Kind::Picture, 500, b"pic");
        s.track().unwrap();
        let first = put(&mut s, Kind::Chunk, 9500, b"alone");
        assert_eq!(s.computer_lacks("k-b").unwrap(), 0, "no other computer");
        s.add_computer("k-b").unwrap();
        s.track().unwrap();
        s.add_computer("k-b").unwrap();
        s.mark_forwarded(std::slice::from_ref(&new)).unwrap();
        let next = |s: &Store| s.for_computer("k-b", 10).unwrap().into_iter().map(|(p, f)| (p.hash, f)).collect::<Vec<_>>();
        assert_eq!(next(&s), [(pic.clone(), false), (first.clone(), false), (new.clone(), true), (old.clone(), false)]);
        s.computer_has("k-b", &[pic, first]).unwrap();
        let live = put(&mut s, Kind::Chunk, 9900, b"live");
        assert_eq!(next(&s).iter().map(|x| &x.0).collect::<Vec<_>>(), [&live, &new, &old], "what comes now goes before the old");
        s.delete_video("home", "camera", 5000, false, false).unwrap();
        assert_eq!(s.computer_lacks("k-b").unwrap(), 2, "one deleted here isn't sent");
        s.remove_computer("k-b").unwrap();
        put(&mut s, Kind::Chunk, 9950, b"after");
        assert_eq!(s.computer_lacks("k-b").unwrap(), 0);
    }

    #[test]
    fn a_home_from_before_shares_what_a_new_version_does() {
        let mut s = store("older");
        s.track().unwrap();
        // as an older version made it, sharing less
        s.db.execute_batch("DROP TRIGGER kv_new; CREATE TRIGGER kv_new AFTER INSERT ON kv WHEN NEW.key IN ('owner') BEGIN SELECT 1; END;").unwrap();
        s.track().unwrap();
        s.set("home_hour12", "1").unwrap();
        let noted: i64 = s.db.query_row("SELECT COUNT(*) FROM changed WHERE key = 'k:home_hour12' AND at > 1", [], |r| r.get(0)).unwrap();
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
        assert_eq!((b.get("owner").unwrap().as_deref(), b.get("viewer:x").unwrap()), (Some("hash"), None));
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
        assert_eq!((a.get("retention").unwrap().as_deref(), c.get("retention").unwrap().as_deref()), (Some("from b"), Some("from b")));
        assert_eq!(c.span("home", None, Kind::Chunk).unwrap(), (Some(1), Some(1)));
        // only what is shared, whatever another computer sends
        assert!(!a.apply("home", &Change { key: "k:viewer:x".into(), at: i64::MAX, value: Some("no".into()) }).unwrap());
        assert!(!a.apply("home", &Change { key: "c:other/k-1".into(), at: i64::MAX, value: Some("{}".into()) }).unwrap());
    }
}
