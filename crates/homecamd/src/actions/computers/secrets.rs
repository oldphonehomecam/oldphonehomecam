//! What opens the home: given to the spares, and forgotten by one that is taken out.

use protocol::computer::Secrets;

use crate::actions::home::this_computer::ThisComputer;

/// The files a computer in charge gives the others, under the store.
pub(crate) const FILES: [&str; 5] = [
    "name.json",
    "name-cert/cert.pem",
    "name-cert/key.pem",
    "name-cert/issued",
    "name-cert/account.json",
];

pub(crate) const SERVER_FILE: &str = "cloud-link.json";

/// The server the home is linked to, as the computer in charge said it.
pub(crate) fn cloud_link(dir: &std::path::Path) -> Option<(String, String)> {
    serde_json::from_slice(&std::fs::read(dir.join(SERVER_FILE)).ok()?).ok()
}

impl ThisComputer {
    /// The owner took this computer out: it keeps its videos, and nothing that opens the home.
    pub(crate) fn thrown_out(&self) {
        eprintln!("homecamd: the owner took this computer out of the home. It keeps its copy of the videos and does nothing more; to join again: ./install.sh --join");
        {
            let mut st = self.store.lock().expect("store lock");
            let _ = st.set("out", "1");
            let _ = st.start_over();
        }
        for f in FILES.iter().chain(&[SERVER_FILE]) {
            let _ = std::fs::remove_file(self.computers.dir.join(f));
        }
        *self.computers.joining.lock().expect("joining lock") = Err(REMOVED.into());
    }

    pub(crate) fn secrets(&self) -> Secrets {
        let read = |f: &str| {
            std::fs::read_to_string(self.computers.dir.join(f))
                .ok()
                .map(|t| (f.to_string(), t))
        };
        Secrets {
            cloud: self.cloud.lock().expect("cloud lock").clone(),
            files: FILES.iter().filter_map(|f| read(f)).collect(),
        }
    }

    pub(crate) fn keep_secrets(&self, s: &Secrets) -> std::io::Result<()> {
        let dir = &self.computers.dir;
        let write = |f: &str, text: &str| {
            let path = dir.join(f);
            if std::fs::read_to_string(&path).is_ok_and(|t| t == text) {
                return Ok(());
            }
            std::fs::create_dir_all(path.parent().expect("under the store"))?;
            platform::write_private(&path, text.as_bytes())
        };
        for (f, text) in s.files.iter().filter(|(f, _)| FILES.contains(&f.as_str())) {
            write(f, text)?;
        }
        if self.computers.own_link {
            return Ok(());
        }
        match &s.cloud {
            Some(link) => write(SERVER_FILE, &serde_json::to_string(link).expect("strings serialize"))?,
            None => {
                let _ = std::fs::remove_file(dir.join(SERVER_FILE));
            }
        }
        self.cloud.lock().expect("cloud lock").clone_from(&s.cloud);
        Ok(())
    }
}

pub(crate) const REMOVED: &str = "the owner took this computer out of the home";
