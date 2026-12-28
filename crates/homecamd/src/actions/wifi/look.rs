//! Finds the videos of a camera the owner typed or found.

use domain::{WifiLogin, WifiLook, WifiTrouble, WifiView};

use crate::adapters::onvif::streams::streams;
use crate::adapters::wifi::at_home::at_home;
use crate::adapters::wifi::picture::picture;
use crate::models::rtsp::address;
use crate::models::rtsp::login::split_login;

/// Where the video is on cameras that don't say (not ONVIF, or with it off): Tapo, Reolink,
/// Hikvision, Dahua, Foscam, others.
/// Each with its small one, where makers give both.
pub(crate) const USUAL: [(&str, Option<&str>); 7] = [
    ("/stream1", Some("/stream2")),
    ("/h264Preview_01_main", Some("/h264Preview_01_sub")),
    ("/Streaming/Channels/101", Some("/Streaming/Channels/102")),
    (
        "/camera/realmonitor?channel=1&subtype=0",
        Some("/camera/realmonitor?channel=1&subtype=1"),
    ),
    ("/videoMain", Some("/videoSub")),
    ("/live/ch00_0", Some("/live/ch00_1")),
    ("/", None),
];

/// What the owner typed, or one found: a host with maybe a port, or a video's whole address.
pub(crate) async fn look(address: &str, login: &WifiLogin) -> Result<WifiLook, String> {
    let address = address.trim();
    let none = |t| {
        Ok(WifiLook {
            views: vec![],
            trouble: Some(t),
        })
    };
    if address.starts_with("rtsp://") {
        // often copied with its login inside
        let (inside, bare) = split_login(address);
        let login = if login.login_name.is_empty() {
            inside.unwrap_or_else(|| login.clone())
        } else {
            login.clone()
        };
        let (host, ..) = address::parts(&bare).ok_or("that isn't a camera's address")?;
        at_home(host).await?;
        return Ok(match picture(&bare, &login).await {
            Ok((size, picture)) => WifiLook {
                views: vec![WifiView {
                    view: bare,
                    small: None,
                    name: String::new(),
                    size,
                    picture,
                }],
                trouble: None,
            },
            Err(t) => WifiLook {
                views: vec![],
                trouble: Some(t),
            },
        });
    }
    let as_view = format!("rtsp://{address}");
    let (host, port, path) = address::parts(&as_view).ok_or("that isn't a camera's address")?;
    if !path.is_empty() {
        return Err("type only the camera's address, like 192.168.1.30, or its whole rtsp:// address".into());
    }
    at_home(host).await?;
    let port = address.contains(':').then_some(port);
    match streams(host, port, login).await {
        Some(Ok(streams)) if !streams.is_empty() => {
            // a recorder's pictures, a few at a time
            let (mut views, mut trouble) = (vec![], None);
            for some in streams.chunks(4) {
                let looks = futures_util::future::join_all(some.iter().map(|s| picture(&s.view, login))).await;
                for (s, r) in some.iter().zip(looks) {
                    match r {
                        Ok((size, picture)) => views.push(WifiView {
                            view: s.view.clone(),
                            small: s.small.clone(),
                            name: s.name.clone(),
                            size,
                            picture,
                        }),
                        Err(t) => trouble = Some(t),
                    }
                }
            }
            return Ok(WifiLook {
                trouble: trouble.filter(|_| views.is_empty()),
                views,
            });
        }
        Some(Err(WifiTrouble::Login)) => return none(WifiTrouble::Login),
        _ => {}
    }
    // one that doesn't say where its video is: the usual places. Only one that lets this login in
    // gets a second question: cameras lock out who tries too often
    let mut last = WifiTrouble::Away;
    for (path, small) in USUAL {
        let at = |path: &str| format!("rtsp://{host}:{}{path}", port.unwrap_or(554));
        let view = at(path);
        match picture(&view, login).await {
            Ok((size, shown)) => {
                // some have it turned off
                let small = match small.map(at) {
                    Some(s) if picture(&s, login).await.is_ok() => Some(s),
                    _ => None,
                };
                return Ok(WifiLook {
                    views: vec![WifiView {
                        view,
                        small,
                        name: String::new(),
                        size,
                        picture: shown,
                    }],
                    trouble: None,
                });
            }
            Err(WifiTrouble::NoVideo) => last = WifiTrouble::NoVideo,
            Err(t) => return none(t),
        }
    }
    none(last)
}
