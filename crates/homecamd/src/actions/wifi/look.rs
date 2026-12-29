//! Finds the videos of a camera the owner typed or found.

use domain::{WifiLogin, WifiLook, WifiTrouble, WifiView};
use protocol::Reason;

use crate::actions::wifi::usual_places::usual_places;
use crate::adapters::onvif::streams::{streams, Stream};
use crate::adapters::wifi::at_home::at_home;
use crate::adapters::wifi::picture::picture;
use crate::models::rtsp::address;
use crate::models::rtsp::login::split_login;

/// What the owner typed, or one found: a host with maybe a port, or a video's whole address.
pub(crate) async fn look(address: &str, login: &WifiLogin) -> Result<WifiLook, Reason> {
    let address = address.trim();
    if address.starts_with("rtsp://") {
        return whole_address(address, login).await;
    }
    let as_view = format!("rtsp://{address}");
    let (host, port, path) = address::parts(&as_view).ok_or(Reason::NotACameraAddress)?;
    if !path.is_empty() {
        return Err(Reason::NotACameraAddress);
    }
    at_home(host).await?;
    let port = address.contains(':').then_some(port);
    match streams(host, port, login).await {
        Some(Ok(streams)) if !streams.is_empty() => return Ok(pictures(&streams, login).await),
        Some(Err(WifiTrouble::Login)) => return Ok(trouble(WifiTrouble::Login)),
        _ => {}
    }
    Ok(match usual_places(host, port, login).await {
        Ok((view, small, shown)) => one(view, small, shown),
        Err(t) => trouble(t),
    })
}

/// A video's whole address: often copied with its login inside.
async fn whole_address(address: &str, login: &WifiLogin) -> Result<WifiLook, Reason> {
    let (inside, bare) = split_login(address);
    let login = if login.login_name.is_empty() {
        inside.unwrap_or_else(|| login.clone())
    } else {
        login.clone()
    };
    let (host, ..) = address::parts(&bare).ok_or(Reason::NotACameraAddress)?;
    at_home(host).await?;
    Ok(match picture(&bare, &login).await {
        Ok(shown) => one(bare, None, shown),
        Err(t) => trouble(t),
    })
}

/// The pictures of each video a camera said it has; a recorder's, a few at a time.
async fn pictures(streams: &[Stream], login: &WifiLogin) -> WifiLook {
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
    WifiLook {
        trouble: trouble.filter(|_| views.is_empty()),
        views,
    }
}

/// No video, and why.
const fn trouble(t: WifiTrouble) -> WifiLook {
    WifiLook {
        views: vec![],
        trouble: Some(t),
    }
}

/// One video, and its small one's address where it has one.
fn one(view: String, small: Option<String>, (size, picture): ((u32, u32), String)) -> WifiLook {
    WifiLook {
        views: vec![WifiView {
            view,
            small,
            name: String::new(),
            size,
            picture,
        }],
        trouble: None,
    }
}
