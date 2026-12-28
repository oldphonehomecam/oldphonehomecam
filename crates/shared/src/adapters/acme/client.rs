//! A certificate from an ACME CA (Let's Encrypt): the server's with the HTTP-01 check served on port 80, a
//! home computer's home name with the DNS-01 check (a TXT its server answers).

use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::Arc;

use instant_acme::{Account, AccountCredentials, NewAccount};

use crate::models::error::Error;

/// Sets (a value) or clears (none) the TXT `_acme-challenge.<name>` for the DNS-01 check.
pub type SetTxt = Arc<dyn Fn(Option<String>) -> Pin<Box<dyn Future<Output = Result<(), Error>> + Send>> + Send + Sync>;

pub struct Acme {
    pub domains: Vec<String>,
    pub email: Option<String>,
    /// ACME directory URL (default: Let's Encrypt production)
    pub directory: String,
    /// extra root CA for the ACME server itself (tests with Pebble)
    pub root: Option<PathBuf>,
    /// where the account, key and certificate are kept
    pub dir: PathBuf,
    /// prove the names with DNS-01 through this, instead of HTTP-01 on port 80
    pub dns: Option<SetTxt>,
}

impl Acme {
    pub(crate) async fn account(&self) -> Result<Account, Error> {
        let builder = || match &self.root {
            Some(r) => Account::builder_with_root(r),
            None => Account::builder(),
        };
        let creds = self.dir.join("account.json");
        if let Ok(j) = std::fs::read(&creds) {
            let c: AccountCredentials = serde_json::from_slice(&j)?;
            return Ok(builder()?.from_credentials(c).await?);
        }
        let contact = self.email.as_ref().map(|e| format!("mailto:{e}"));
        let contacts: Vec<&str> = contact.iter().map(String::as_str).collect();
        let (account, c) = builder()?
            .create(
                &NewAccount {
                    contact: &contacts,
                    terms_of_service_agreed: true,
                    only_return_existing: false,
                },
                self.directory.clone(),
                None,
            )
            .await?;
        std::fs::create_dir_all(&self.dir)?;
        platform::write_private(&creds, &serde_json::to_vec(&c)?)?;
        Ok(account)
    }
}
