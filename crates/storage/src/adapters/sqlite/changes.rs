//! Settings changed here, and those changed on another computer.

use domain::{CameraSettings, Ms};
use protocol::computer::Change;
use rusqlite::{params, OptionalExtension};

use crate::adapters::error::Result;
use crate::adapters::sqlite::store::Changes;
use crate::models::safe_id::safe_id;
use crate::models::shared_settings::shared;

impl Changes<'_> {
    /// The settings changed after change number `after`, and the last number.
    pub fn since(&self, home_id: &str, after: i64) -> Result<(Vec<Change>, i64)> {
        let mut st = self
            .store
            .db
            .prepare("SELECT key, at, gone, n FROM changed WHERE n > ?1 ORDER BY n")?;
        let rows = st
            .query_map([after], |r| {
                Ok((r.get::<_, String>(0)?, r.get(1)?, r.get::<_, bool>(2)?, r.get(3)?))
            })?
            .collect::<rusqlite::Result<Vec<(String, Ms, bool, i64)>>>()?;
        let last = rows.iter().map(|r| r.3).max().unwrap_or(after);
        let mut out = vec![];
        for (key, at, gone, _) in rows {
            let value = match key.split_once(':') {
                _ if gone => None,
                Some(("k", k)) => self.store.settings().get(k)?,
                Some(("c", c)) => match c.split_once('/').filter(|(s, _)| *s == home_id) {
                    Some((_, id)) => self
                        .store
                        .cameras()
                        .get(home_id, id)?
                        .map(|c| serde_json::json!({ "name": c.name, "settings": c.settings }).to_string()),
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
        let have: Option<Ms> = self
            .store
            .db
            .query_row("SELECT at FROM changed WHERE key = ?1", [&c.key], |r| r.get(0))
            .optional()?;
        Ok(known && have.is_none_or(|at| c.at > at))
    }

    /// Take a change made on another computer, if it is newer.
    pub fn apply(&self, home_id: &str, c: &Change) -> Result<bool> {
        if !self.is_newer(c)? {
            return Ok(false);
        }
        match (c.key.split_once(':'), &c.value) {
            (Some(("k", k)), Some(v)) => self.store.settings().set(k, v)?,
            (Some(("k", k)), None) => self.store.settings().delete(k)?,
            (Some(("c", camera)), v) => {
                let Some((_, id)) = camera.split_once('/').filter(|(s, id)| *s == home_id && safe_id(id)) else {
                    return Ok(false);
                };
                match v
                    .as_deref()
                    .and_then(|v| serde_json::from_str::<serde_json::Value>(v).ok())
                {
                    Some(v) => {
                        let settings: CameraSettings =
                            serde_json::from_value(v["settings"].clone()).unwrap_or_default();
                        self.store.cameras().upsert(
                            home_id,
                            id,
                            v["name"].as_str().unwrap_or("Camera"),
                            Some(&settings),
                            None,
                        )?;
                    }
                    None => self.store.cameras().remove(home_id, id)?,
                }
            }
            _ => return Ok(false),
        }
        self.applied(c)?;
        Ok(true)
    }

    /// This store has that change now, made when it was made there.
    pub fn applied(&self, c: &Change) -> Result<()> {
        self.store.db.execute(
            "INSERT INTO changed (key, at, gone, n) VALUES (?1, ?2, ?3, (SELECT coalesce(max(n), 0) + 1 FROM changed))
             ON CONFLICT (key) DO UPDATE SET at = excluded.at, gone = excluded.gone, n = excluded.n",
            params![c.key, c.at, c.value.is_none()],
        )?;
        Ok(())
    }
}
