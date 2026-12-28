//! Starts the recorders of the home's Wi-Fi cameras.

use std::net::IpAddr;
use std::sync::Arc;

use tokio::sync::watch;

use crate::actions::state::this_computer::ThisComputer;
use crate::actions::wifi::record::record;
use crate::adapters::wifi::cameras::stop;

/// The recorders of all the home has.
pub(crate) fn start_all(computer: &Arc<ThisComputer>) {
    let ids: Vec<String> = computer.wifi.kept.lock().expect("wifi lock").keys().cloned().collect();
    for id in ids {
        start(computer, &id);
    }
}

/// Start one's recorder (its last one is stopped).
pub(crate) fn start(computer: &Arc<ThisComputer>, id: &str) {
    // cameras here send to this computer's own page, which knows who is in charge of the home
    let Some(http) = computer.reach.serves.0 else {
        return eprintln!("homecamd: Wi-Fi cameras need the page at HTTP_ADDR");
    };
    let ip = if http.ip().is_unspecified() {
        IpAddr::from([127, 0, 0, 1])
    } else {
        http.ip()
    };
    let to = format!("http://{ip}:{}", http.port());
    let mut kept = computer.wifi.kept.lock().expect("wifi lock");
    let Some(k) = kept.get_mut(id) else { return };
    let (tell, told) = watch::channel(());
    let last = k.recorder.take();
    let recording = record(computer.clone(), id.to_string(), k.dir.clone(), to, told);
    // one at a time: they'd share the folder
    k.recorder = Some((
        tell,
        tokio::spawn(async move {
            stop(last).await;
            recording.await;
        }),
    ));
}
