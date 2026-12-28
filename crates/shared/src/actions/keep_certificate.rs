//! Keeps a valid certificate from the CA installed, renewed after 60 days.

use std::sync::Arc;
use std::time::Duration;

use crate::adapters::acme::Acme;
use crate::adapters::clock::unix;
use crate::adapters::tls::Certs;

impl Acme {
    /// Keep a valid certificate installed: load the saved one, and order a new one when there is
    /// none or it is 60 days old. Runs forever.
    pub async fn run(self, certs: Arc<Certs>) {
        let (cert, key, issued) = (
            self.dir.join("cert.pem"),
            self.dir.join("key.pem"),
            self.dir.join("issued"),
        );
        loop {
            let age = std::fs::read_to_string(&issued)
                .ok()
                .and_then(|s| s.trim().parse::<u64>().ok())
                .map(|t| unix().saturating_sub(t));
            if let (Some(age), Ok(c), Ok(k)) = (age, std::fs::read(&cert), std::fs::read(&key)) {
                if !certs.has_cert() {
                    if let Err(e) = certs.install(&c, &k) {
                        eprintln!("homecamd: saved certificate unusable: {e}");
                    }
                }
                let renew_in = (60 * 86400u64).saturating_sub(age);
                if renew_in > 0 && certs.has_cert() {
                    tokio::time::sleep(Duration::from_secs(renew_in.min(86400))).await;
                    continue;
                }
            }
            match self.order(&certs).await {
                Ok((c, k)) => {
                    let saved = std::fs::create_dir_all(&self.dir)
                        .and_then(|()| platform::write_private(&key, k.as_bytes()))
                        .and_then(|()| std::fs::write(&cert, c.as_bytes()))
                        .and_then(|()| std::fs::write(&issued, unix().to_string()));
                    if let Err(e) = saved {
                        eprintln!("homecamd: certificate not saved: {e}");
                    }
                    match certs.install(c.as_bytes(), k.as_bytes()) {
                        Ok(()) => eprintln!("homecamd: certificate issued for {}", self.domains.join(", ")),
                        Err(e) => eprintln!("homecamd: issued certificate unusable: {e}"),
                    }
                }
                Err(e) => {
                    eprintln!("homecamd: certificate order failed ({e}); retrying in an hour");
                    tokio::time::sleep(Duration::from_secs(3600)).await;
                }
            }
        }
    }
}
