//! A camera's address and login, kept or changed.

use std::path::Path;

use shared::token;

use crate::adapters::wifi::cameras::{Kept, Wifi, FILE, MOST};
use crate::models::rtsp::address;
use crate::models::rtsp::source::Source;

impl Wifi {
    /// Keep one: `None` for a new camera. Its id, and the others that got its new login with it: the
    /// cameras of one recorder share theirs.
    pub(crate) fn keep(&self, camera: Option<String>, source: Source) -> Result<(String, Vec<String>), String> {
        let mut kept = self.kept.lock().expect("wifi lock");
        // the same video again is the same camera, with a new login
        let known = camera.or_else(|| {
            kept.iter()
                .find(|(_, k)| k.source.view == source.view)
                .map(|(id, _)| id.clone())
        });
        if let Some(id) = known {
            let old = kept
                .get(&id)
                .ok_or("the home doesn't have this Wi-Fi camera any more")?
                .source
                .clone();
            let host = |view: &str| address::parts(view).map(|p| p.0.to_string());
            let mut others = vec![];
            for (other, k) in kept.iter_mut() {
                let new = if *other == id {
                    // a new login for the same video: its small one is still where it was
                    let small = source
                        .small
                        .clone()
                        .or_else(|| old.small.clone().filter(|_| old.view == source.view));
                    Source {
                        small,
                        ..source.clone()
                    }
                } else if old.login != source.login
                    && k.source.login == old.login
                    && host(&k.source.view) == host(&old.view)
                {
                    others.push(other.clone());
                    Source {
                        login: source.login.clone(),
                        ..k.source.clone()
                    }
                } else {
                    continue;
                };
                write_private(&k.dir.join(FILE), &new).map_err(|e| e.to_string())?;
                (k.source, k.trouble) = (new, None);
            }
            return Ok((id, others));
        }
        if kept.len() >= MOST {
            return Err(format!("this home has {MOST} Wi-Fi cameras already"));
        }
        let dir = self.dir.join(&token::token()[..12]);
        platform::private_dir(&dir).map_err(|e| e.to_string())?;
        let id = recorder::camera_id(&dir)?;
        write_private(&dir.join(FILE), &source).map_err(|e| e.to_string())?;
        kept.insert(
            id.clone(),
            Kept {
                dir,
                source,
                trouble: None,
                recorder: None,
            },
        );
        Ok((id, vec![]))
    }
}

/// Written whole, for this user's eyes only.
pub(crate) fn write_private(file: &Path, source: &Source) -> std::io::Result<()> {
    let part = file.with_extension("part");
    platform::write_private(&part, &serde_json::to_vec(source).expect("a source serializes"))?;
    std::fs::rename(part, file)
}
