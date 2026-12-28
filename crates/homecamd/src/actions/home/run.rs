//! Runs the home computer: everything it does all the time, started once.

use shared::Error;

use crate::actions::cloud::keep_linked::keep_linked;
use crate::actions::computers::watch_over;
use crate::actions::home::in_charge::while_in_charge;
use crate::actions::home::keep_name::keep_name;
use crate::actions::home::limits::keep_to_limits;
use crate::actions::home::open_home::open_home;
use crate::actions::home::recognise::keep_looking;
use crate::actions::page::serve::serve_page;
use crate::actions::wifi::start::start_all;
use crate::adapters::mdns::announce::announce_home;
use crate::config::computer::settings::Config;

/// The home computer, until it fails.
pub async fn run(cfg: Config) -> Result<(), Error> {
    let (computer, own) = open_home(&cfg)?;
    keep_to_limits(&computer);
    let naming = serve_page(&cfg, &computer, own).await?;
    if !computer.has_cloud() {
        eprintln!("homecamd: no CLOUD_URL: serving the LAN only");
    }
    start_all(&computer);
    let https = cfg.https.map(|a| a.port());
    // phones on the home Wi-Fi find it without typing an address
    let announced = while_in_charge(&computer, || async {
        let Some(http) = cfg.http else { return };
        loop {
            let several = computer.several();
            let _said = announce_home(
                &computer.home_id,
                &computer.home_name(),
                several.as_deref(),
                computer.lan_ip(),
                http,
                https,
            );
            computer.reach.renamed.notified().await;
        }
    });
    let named = while_in_charge(&computer, || async {
        let Some((server, ca, by_name)) = &naming else { return };
        keep_name(
            computer.clone(),
            server.clone(),
            cfg.ca.clone(),
            ca.clone(),
            cfg.store.clone(),
            by_name.clone(),
        )
        .await;
    });
    let linked = while_in_charge(&computer, || async {
        let Some((server, token)) = computer.cloud.linked.lock().expect("cloud lock").clone() else {
            return;
        };
        if let Err(e) = keep_linked(computer.clone(), server, token, cfg.ca.clone()).await {
            eprintln!("homecamd: cloud link: {e}");
        }
    });
    let looked = while_in_charge(&computer, || keep_looking(&computer, cfg.index.as_deref()));
    tokio::join!(watch_over::run(computer.clone()), announced, named, linked, looked);
    Ok(())
}
