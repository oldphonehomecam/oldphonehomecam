//! A camera that doesn't say where its video is (not ONVIF, or with it off): its video is looked for where
//! makers usually put it.

use domain::{WifiLogin, WifiTrouble};

use crate::adapters::wifi::picture::picture;

/// Where the video is on cameras that don't say: Tapo, Reolink, Hikvision, Dahua, Foscam, others.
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

/// What one found at the usual places shows: its video's address, its small one's, and its size and
/// picture.
pub(crate) type Found = (String, Option<String>, ((u32, u32), String));

/// The first of the usual places with a video on `host`, or what is wrong. Only one that lets this login
/// in gets a second question: cameras lock out who tries too often.
pub(crate) async fn usual_places(host: &str, port: Option<u16>, login: &WifiLogin) -> Result<Found, WifiTrouble> {
    let mut last = WifiTrouble::Away;
    for (path, small) in USUAL {
        let at = |path: &str| format!("rtsp://{host}:{}{path}", port.unwrap_or(554));
        let view = at(path);
        match picture(&view, login).await {
            Ok(shown) => {
                // some have it turned off
                let small = match small.map(at) {
                    Some(s) if picture(&s, login).await.is_ok() => Some(s),
                    _ => None,
                };
                return Ok((view, small, shown));
            }
            Err(WifiTrouble::NoVideo) => last = WifiTrouble::NoVideo,
            Err(t) => return Err(t),
        }
    }
    Err(last)
}
