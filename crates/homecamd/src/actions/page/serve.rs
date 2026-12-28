//! Serves the home computer's page, on HTTP and HTTPS.

use std::net::SocketAddr;
use std::sync::Arc;

use shared::tls::Certs;
use shared::Error;

use crate::actions::home::keep_name::Ca;
use crate::actions::home::this_computer::ThisComputer;
use crate::actions::page::routes;
use crate::adapters::names::by_name::ByName;
use crate::config::computer::settings::Config;

/// What the home's name needs: the names server, the CA, and where its certificate goes.
pub(crate) type Naming = (String, Ca, Arc<ByName>);

/// Serve it from now on. `own`: this computer's own certificate, for HTTPS.
pub(crate) async fn serve_page(
    cfg: &Config,
    computer: &Arc<ThisComputer>,
    own: Option<Arc<Certs>>,
) -> Result<Option<Naming>, Error> {
    let app = routes::app(computer.clone(), cfg.web.clone());
    if let Some(addr) = cfg.http {
        let listener = tokio::net::TcpListener::bind(addr).await?;
        eprintln!("homecamd: web app for the LAN on http://{addr} (watching only)");
        let app = app.clone();
        tokio::spawn(
            async move { axum::serve(listener, app.into_make_service_with_connect_info::<SocketAddr>()).await },
        );
    }
    let mut naming = None;
    if let (Some(addr), Some(own)) = (cfg.https, own) {
        let by_name = Arc::new(ByName {
            own,
            named: Arc::default(),
            suffix: std::sync::RwLock::default(),
        });
        let listener = tokio::net::TcpListener::bind(addr).await?;
        match &cfg.names {
            Some(server) => {
                eprintln!("homecamd: web app for the LAN on https://{addr} (by the home's name: a real certificate)");
                let ca = Ca { directory: cfg.acme.0.clone(), root: cfg.acme.1.clone() };
                naming = Some((server.clone(), ca, by_name.clone()));
            }
            None => eprintln!("homecamd: web app for the LAN on https://{addr} (self-signed: browsers warn once; NAMES_SERVER gives a real certificate)"),
        }
        tokio::spawn(shared::tls::serve_tls(
            listener,
            shared::tls::server_config(by_name),
            app,
        ));
    }
    Ok(naming)
}
