//! The home's cameras and their settings.

use domain::{Camera, CameraSettings, Ms};
use rusqlite::{params, OptionalExtension};

use crate::adapters::error::Result;
use crate::adapters::sqlite::store::Cameras;

impl Cameras<'_> {
    pub fn list(&self, home_id: &str) -> Result<Vec<Camera>> {
        let mut st = self
            .store
            .db
            .prepare("SELECT id, name, settings, seen FROM cameras WHERE home_id = ?1 ORDER BY name")?;
        let rows = st.query_map([home_id], |r| {
            Ok(Camera {
                id: r.get(0)?,
                name: r.get(1)?,
                settings: serde_json::from_str(&r.get::<_, String>(2)?).unwrap_or_default(),
                seen: r.get(3)?,
                online: false,
                pending: false,
                talks: false,
                recognises: false,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn get(&self, home_id: &str, id: &str) -> Result<Option<Camera>> {
        let mut st = self
            .store
            .db
            .prepare_cached("SELECT id, name, settings, seen FROM cameras WHERE home_id = ?1 AND id = ?2")?;
        Ok(st
            .query_row(params![home_id, id], |r| {
                Ok(Camera {
                    id: r.get(0)?,
                    name: r.get(1)?,
                    settings: serde_json::from_str(&r.get::<_, String>(2)?).unwrap_or_default(),
                    seen: r.get(3)?,
                    online: false,
                    pending: false,
                    talks: false,
                    recognises: false,
                })
            })
            .optional()?)
    }

    /// Add or rename a camera, or change its settings; `seen` is updated when given.
    pub fn upsert(
        &self,
        home_id: &str,
        id: &str,
        name: &str,
        settings: Option<&CameraSettings>,
        seen: Option<Ms>,
    ) -> Result<Camera> {
        let current = self.get(home_id, id)?;
        let settings = settings
            .copied()
            .or_else(|| current.as_ref().map(|c| c.settings))
            .unwrap_or_default();
        let seen = seen.or_else(|| current.as_ref().map(|c| c.seen)).unwrap_or(0);
        self.store.db.execute(
            "INSERT INTO cameras (home_id, id, name, settings, seen) VALUES (?1,?2,?3,?4,?5)
             ON CONFLICT (home_id, id) DO UPDATE SET name = excluded.name, settings = excluded.settings, seen = excluded.seen",
            params![home_id, id, name, serde_json::to_string(&settings).expect("settings serialize"), seen],
        )?;
        Ok(Camera {
            id: id.into(),
            name: name.into(),
            settings,
            seen,
            online: false,
            pending: false,
            talks: false,
            recognises: false,
        })
    }

    pub fn remove(&self, home_id: &str, id: &str) -> Result<()> {
        self.store.db.execute(
            "DELETE FROM cameras WHERE home_id = ?1 AND id = ?2",
            params![home_id, id],
        )?;
        Ok(())
    }
}
