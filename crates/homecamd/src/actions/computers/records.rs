//! The home's computers in its settings, and the lists of what each lacks.

use std::collections::HashMap;
use std::net::SocketAddr;

use shared::clock::now_ms;
use shared::Error;

use crate::actions::state::this_computer::ThisComputer;
use crate::models::computers::{Computer, RECORD};

/// The home's computers by id, this one too; none while it is the only one.
pub(crate) fn records(computer: &ThisComputer) -> HashMap<String, Computer> {
    let rows = computer.store().settings().with_prefix(RECORD).unwrap_or_default();
    rows.into_iter()
        .filter_map(|(k, v)| Some((k[RECORD.len()..].to_string(), serde_json::from_str(&v).ok()?)))
        .collect()
}

/// Has this computer company, or does it look for it? Decides whether it may be in charge at once.
pub(crate) fn alone(store: &storage::Store, joins: bool) -> bool {
    !joins
        && store.settings().with_prefix(RECORD).is_ok_and(|r| r.len() < 2)
        && store.settings().get("out").is_ok_and(|o| o.is_none())
}

impl ThisComputer {
    /// This computer's id, when the home has several.
    pub(crate) fn several(&self) -> Option<String> {
        (records(self).len() > 1).then(|| self.computers.key.id.clone())
    }

    /// Another computer (which signed for `key`) is in the home from now on.
    pub(crate) fn let_in(&self, id: &str, key: &str, name: &str, at: SocketAddr) -> Result<(), Error> {
        let me = &self.computers;
        let st = self.store();
        st.changes().track()?;
        if st.settings().get(&format!("{RECORD}{}", me.key.id))?.is_none() {
            let own = Computer {
                key: me.key.public.clone(),
                name: me.name.clone(),
                joined: self.started,
                at: self.answers_at().ok_or("no HTTPS page")?,
                certificate: me.certificate.clone(),
            };
            st.settings()
                .set(&format!("{RECORD}{}", me.key.id), &serde_json::to_string(&own)?)?;
        }
        if st.settings().get("main")?.is_none() {
            st.settings().set("main", &me.key.id)?;
        }
        let c = Computer {
            key: key.into(),
            name: name.into(),
            joined: now_ms(),
            at: at.to_string(),
            certificate: String::new(),
        };
        st.settings()
            .set(&format!("{RECORD}{id}"), &serde_json::to_string(&c)?)?;
        st.computers().add(id)?;
        drop(st);
        eprintln!("homecamd: {name} ({id}) is one of this home's computers now");
        self.health_changed.notify_one();
        Ok(())
    }

    /// The store keeps what each of the other computers in the records lacks, and nobody else.
    pub(crate) fn follow_records(&self) {
        let known = records(self);
        if known.is_empty() {
            return;
        }
        let st = self.store();
        let r = st.changes().track().and_then(|()| {
            for id in known.keys().filter(|id| **id != self.computers.key.id) {
                st.computers().add(id)?;
            }
            for id in st.computers().list()? {
                if !known.contains_key(&id) {
                    st.computers().remove(&id)?;
                }
            }
            Ok(())
        });
        if let Err(e) = r {
            eprintln!("homecamd: the other computers' lists: {e}");
        }
    }
}
