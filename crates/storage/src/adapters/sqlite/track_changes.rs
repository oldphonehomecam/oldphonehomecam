//! SQLite triggers note what other computers of the home need, whichever program writes.

use crate::adapters::error::Result;
use crate::adapters::sqlite::store::Changes;
use crate::models::shared_settings::{SHARED, SHARED_PREFIXES};

const TABLES: &str = include_str!("computers.sql");

/// The time now in SQL, UTC ms.
const NOW: &str = "CAST(unixepoch('subsec') * 1000 AS INTEGER)";

/// [`shared`](crate::shared), in SQL, of `row`.key.
fn shared_sql(row: &str) -> String {
    let whole = SHARED.map(|k| format!("'{k}'")).join(",");
    let prefixes = SHARED_PREFIXES
        .map(|p| format!("substr({row}.key, 1, {}) = '{p}'", p.len()))
        .join(" OR ");
    format!("({row}.key IN ({whole}) OR {prefixes})")
}

/// Note a change of `key` (an SQL expression) now; `gone`: 1 for a deleted one.
fn note(key: &str, gone: u8) -> String {
    format!(
        "INSERT INTO changed (key, at, gone, n) VALUES ({key}, {NOW}, {gone}, (SELECT coalesce(max(n), 0) + 1 FROM changed))
         ON CONFLICT (key) DO UPDATE SET at = max(excluded.at, changed.at + 1), gone = excluded.gone, n = excluded.n;"
    )
}

impl Changes<'_> {
    /// Start keeping what other computers need. Safe to call again.
    pub fn track(&self) -> Result<()> {
        let (new, old) = (shared_sql("NEW"), shared_sql("OLD"));
        let (set, del) = (note("'k:' || NEW.key", 0), note("'k:' || OLD.key", 1));
        let (camera_set, camera_del) = (
            note("'c:' || NEW.home_id || '/' || NEW.id", 0),
            note("'c:' || OLD.home_id || '/' || OLD.id", 1),
        );
        let tx = self.store.db.unchecked_transaction()?;
        tx.execute_batch(TABLES)?;
        // the kv ones are made anew: they name what's shared, and a new version may share more
        tx.execute_batch(&format!(
            "DROP TRIGGER IF EXISTS kv_new;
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
    pub fn start_over(&self) -> Result<()> {
        self.track()?;
        let tx = self.store.db.unchecked_transaction()?;
        tx.execute_batch(&format!("DELETE FROM kv WHERE {}; DELETE FROM cameras; DELETE FROM computers; DELETE FROM to_computer; DELETE FROM changed;", shared_sql("kv")))?;
        tx.commit()?;
        Ok(())
    }
}
