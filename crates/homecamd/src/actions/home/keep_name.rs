//! The home's name (docs/ARCHITECTURE.md, Moving the bytes): a real certificate for its HTTPS
//! page, so a browser camera opens it with no warning.
//!
//! The home computer asks the names server (`NAMES_SERVER`, ours) once for an id, kept in
//! `<store>/name.json`. It gets a certificate for `*.<id>.<zone>` from Let's Encrypt, proving it
//! with a TXT that server answers, and renews it every 60 days. Its page is then
//! `https://<its address with dashes>.<id>.<zone>:<port>`: the names server reads the address
//! back from the name. Browsers that open it by its address still get the self-signed one.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use shared::acme::{Acme, SetTxt};
use shared::Error;

use crate::actions::home::this_computer::ThisComputer;
use crate::adapters::names::by_name::ByName;
use crate::adapters::names::server::post;
use crate::models::home_name::Name;

/// Where the ACME CA is: Let's Encrypt, or `ACME_DIRECTORY` (with `ACME_ROOT`) for tests.
#[derive(Clone)]
pub struct Ca {
    pub directory: String,
    pub root: Option<PathBuf>,
}

/// Get the home's name (once), then keep its certificate. Retries every hour while the names
/// server can't be reached. Runs forever.
pub(crate) async fn keep_name(
    computer: Arc<ThisComputer>,
    server: String,
    server_ca: Option<PathBuf>,
    ca: Ca,
    dir: PathBuf,
    by_name: Arc<ByName>,
) {
    let name = loop {
        match name(&server, &dir, server_ca.as_deref()).await {
            Ok(n) => break n,
            Err(e) => {
                eprintln!(
                    "homecamd: no home name yet ({e}); browsers warn once on the HTTPS page; trying again in an hour"
                );
                tokio::time::sleep(Duration::from_secs(3600)).await;
            }
        }
    };
    let domain = name.domain();
    *by_name.suffix.write().expect("name lock") = Some(format!(".{domain}"));
    *computer.named.lock().expect("name lock") = Some((domain.clone(), by_name.named.clone()));
    eprintln!("homecamd: this home's name is *.{domain}");
    let acme = Acme {
        domains: vec![format!("*.{domain}")],
        email: None,
        directory: ca.directory,
        root: ca.root,
        dir: dir.join("name-cert"),
        dns: Some(set_txt(server, name, server_ca)),
    };
    acme.run(by_name.named.clone()).await;
}

/// The home's name: kept in `dir/name.json`, else a new one from the names server.
pub(crate) async fn name(server: &str, dir: &Path, ca: Option<&Path>) -> Result<Name, Error> {
    let f = dir.join("name.json");
    if let Ok(n) = std::fs::read(&f)
        .map_err(Error::from)
        .and_then(|b| serde_json::from_slice::<Name>(&b).map_err(Error::from))
    {
        return Ok(n);
    }
    let n: Name = serde_json::from_str(&post(server, "/api/names", "{}", ca).await?)?;
    if !shared::name_id::valid_name_id(&n.id) || n.zone.is_empty() {
        return Err(format!("the names server gave an unusable name: {n:?}").into());
    }
    platform::write_private(&f, &serde_json::to_vec(&n)?)?;
    Ok(n)
}

pub(crate) fn set_txt(server: String, name: Name, ca: Option<PathBuf>) -> SetTxt {
    Arc::new(move |value| {
        let (server, ca) = (server.clone(), ca.clone());
        let body = serde_json::json!({ "id": name.id, "secret": name.secret, "value": value }).to_string();
        Box::pin(async move { post(&server, "/api/names/txt", &body, ca.as_deref()).await.map(|_| ()) })
    })
}
