//! Where a camera's videos are.

use domain::{WifiLogin, WifiTrouble};

use crate::adapters::onvif::ask::{ask, refused};
use crate::adapters::onvif::login::{clock, Login};
use crate::adapters::onvif::profiles::best;
use crate::adapters::onvif::xml::{inner, text, url};
use crate::models::escaping::esc;

/// Where cameras serve it when nothing says: most, Tapo, Reolink and others.
pub(crate) const PORTS: [u16; 5] = [80, 2020, 8000, 8080, 8899];

pub(crate) const SERVICE: &str = "/onvif/device_service";

/// A camera's video: its address, and what it's called there.
#[derive(Debug, PartialEq, Eq, Clone)]
pub(crate) struct Stream {
    pub(crate) view: String,
    /// the same pictures, small
    pub(crate) small: Option<String>,
    pub(crate) name: String,
}

/// The videos of the camera at `host`: one per picture it takes, the best up to 1080 lines. `None`
/// when nothing there speaks ONVIF.
pub(crate) async fn streams(
    host: &str,
    port: Option<u16>,
    login: &WifiLogin,
) -> Option<Result<Vec<Stream>, WifiTrouble>> {
    let one = port.map(|p| [p]);
    for &port in one.as_ref().map_or(&PORTS[..], |p| &p[..]) {
        // the time is told to everyone; a camera whose clock is wrong refuses a login made with ours
        let Some(when) = ask(
            host,
            port,
            SERVICE,
            None,
            r#"<GetSystemDateAndTime xmlns="http://www.onvif.org/ver10/device/wsdl"/>"#,
        )
        .await
        else {
            continue;
        };
        let ahead = clock(&when).map_or(0, |t| t - jiff::Timestamp::now().as_second());
        return Some(videos(host, port, &Login { login, ahead }).await);
    }
    None
}

pub(crate) async fn videos(host: &str, port: u16, login: &Login<'_>) -> Result<Vec<Stream>, WifiTrouble> {
    let get = |path: String, body: String| async move {
        let r = ask(host, port, &path, Some(login), &body)
            .await
            .ok_or(WifiTrouble::Away)?;
        if refused(&r) {
            return Err(WifiTrouble::Login);
        }
        Ok(r)
    };
    let caps = get(SERVICE.into(), r#"<GetCapabilities xmlns="http://www.onvif.org/ver10/device/wsdl"><Category>Media</Category></GetCapabilities>"#.into()).await?;
    let media = inner(&caps, "Media")
        .into_iter()
        .find_map(|m| text(m, "XAddr"))
        .and_then(|u| Some(url(&u)?.2.to_string()))
        .unwrap_or_else(|| "/onvif/Media".into());
    let profiles = get(
        media.clone(),
        r#"<GetProfiles xmlns="http://www.onvif.org/ver10/media/wsdl"/>"#.into(),
    )
    .await?;
    let video = async |token: &str| -> Result<Option<String>, WifiTrouble> {
        let body = format!(
            r#"<GetStreamUri xmlns="http://www.onvif.org/ver10/media/wsdl"><StreamSetup><Stream xmlns="http://www.onvif.org/ver10/schema">RTP-Unicast</Stream><Transport xmlns="http://www.onvif.org/ver10/schema"><Protocol>RTSP</Protocol></Transport></StreamSetup><ProfileToken>{}</ProfileToken></GetStreamUri>"#,
            esc(token)
        );
        let uri = text(&get(media.clone(), body).await?, "Uri");
        // the address it was reached at, not the one it believes it has; and no login in it
        Ok(uri
            .and_then(|u| stream_at(&u))
            .map(|(port, path)| format!("rtsp://{host}:{port}{path}")))
    };
    let mut out: Vec<Stream> = vec![];
    for (large, small) in best(&profiles) {
        let Some(view) = video(&large).await? else { continue };
        if out.iter().any(|s| s.view == view) {
            continue;
        }
        let small = match small {
            Some(token) => video(&token).await.ok().flatten().filter(|s| *s != view),
            None => None,
        };
        out.push(Stream {
            view,
            small,
            name: String::new(),
        });
    }
    if out.len() > 1 {
        for (i, s) in out.iter_mut().enumerate() {
            s.name = format!("Camera {}", i + 1);
        }
    }
    Ok(out)
}

/// Port and path of a video's address (`rtsp://[login@]host[:port]/path`).
pub(crate) fn stream_at(uri: &str) -> Option<(u16, String)> {
    let rest = uri.trim().strip_prefix("rtsp://")?;
    let (hp, path) = rest.find('/').map_or((rest, ""), |i| rest.split_at(i));
    let hp = hp.rsplit('@').next()?;
    let port = hp.rsplit_once(':').and_then(|(_, p)| p.parse().ok()).unwrap_or(554);
    Some((port, path.to_string()))
}
