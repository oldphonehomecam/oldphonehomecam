//! The home's settings, by key.

use rusqlite::{params, OptionalExtension};

use crate::adapters::error::Result;
use crate::adapters::sqlite::store::Settings;

impl Settings<'_> {
    pub fn get(&self, key: &str) -> Result<Option<String>> {
        let mut st = self.store.db.prepare_cached("SELECT value FROM kv WHERE key = ?1")?;
        Ok(st.query_row([key], |r| r.get(0)).optional()?)
    }

    /// Its value, if it has one and it can be read.
    pub fn value(&self, key: &str) -> Option<String> {
        self.get(key).ok().flatten()
    }

    /// Does it have a value (that can be read)?
    pub fn is_set(&self, key: &str) -> bool {
        self.value(key).is_some()
    }

    /// All keys starting with `prefix`, with their values, in key order.
    pub fn with_prefix(&self, prefix: &str) -> Result<Vec<(String, String)>> {
        let mut st = self
            .store
            .db
            .prepare("SELECT key, value FROM kv WHERE substr(key, 1, length(?1)) = ?1 ORDER BY key")?;
        let rows = st.query_map([prefix], |r| Ok((r.get(0)?, r.get(1)?)))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn delete(&self, key: &str) -> Result<()> {
        self.store.db.execute("DELETE FROM kv WHERE key = ?1", [key])?;
        Ok(())
    }

    pub fn set(&self, key: &str, value: &str) -> Result<()> {
        self.store.db.execute(
            "INSERT INTO kv (key, value) VALUES (?1, ?2) ON CONFLICT (key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )?;
        Ok(())
    }
}
