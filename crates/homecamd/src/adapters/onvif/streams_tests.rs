//! A camera is asked for its videos.

use domain::{WifiLogin, WifiTrouble};

use crate::adapters::onvif::fake_camera::camera;
use crate::adapters::onvif::streams::{stream_at, streams};
use crate::adapters::onvif::xml::{unescape, url};

#[test]
fn where_a_video_is() {
    assert_eq!(
        stream_at("rtsp://a:b@10.0.0.2:8554/live?x=1"),
        Some((8554, "/live?x=1".into()))
    );
    assert_eq!(stream_at("rtsp://10.0.0.2/s1"), Some((554, "/s1".into())));
    assert_eq!(stream_at("http://10.0.0.2/s1"), None);
    assert_eq!(
        url("http://10.0.0.2:8000/onvif/Media"),
        Some(("10.0.0.2", 8000, "/onvif/Media"))
    );
    assert_eq!(unescape("a?x=1&amp;y=2"), "a?x=1&y=2");
}

#[tokio::test]
async fn a_camera_tells_where_its_videos_are() {
    let port = camera("right").await;
    let login = |p: &str| WifiLogin {
        login_name: "me".into(),
        password: p.into(),
    };
    let got = streams("127.0.0.1", Some(port), &login("right"))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        got.iter()
            .map(|s| (s.view.as_str(), s.name.as_str()))
            .collect::<Vec<_>>(),
        [
            ("rtsp://127.0.0.1:8554/hd1?a=1&b=2", "Camera 1"),
            ("rtsp://127.0.0.1:8554/big2?a=1&b=2", "Camera 2")
        ]
    );
    assert_eq!(
        got.iter().map(|s| s.small.as_deref()).collect::<Vec<_>>(),
        [Some("rtsp://127.0.0.1:8554/low1?a=1&b=2"), None]
    );
    assert_eq!(
        streams("127.0.0.1", Some(port), &login("wrong")).await,
        Some(Err(WifiTrouble::Login))
    );
    assert_eq!(streams("127.0.0.1", Some(1), &login("x")).await, None, "nothing there");
}
