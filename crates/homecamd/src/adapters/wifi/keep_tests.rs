//! Logins are for this account only.

use std::path::Path;

use domain::WifiLogin;

use crate::adapters::wifi::cameras::{Wifi, FILE};
use crate::models::rtsp::source::Source;

pub(crate) fn source(view: &str, password: &str) -> Source {
    Source {
        view: view.into(),
        small: Some(format!("{view}-small")),
        size: (1280, 720),
        login: WifiLogin {
            login_name: "me".into(),
            password: password.into(),
        },
    }
}

#[tokio::test]
async fn logins_are_kept_for_this_account_only_and_go_with_the_camera() {
    use std::os::unix::fs::PermissionsExt;
    let store = std::env::temp_dir().join(format!("homecam-wifi-{}", std::process::id()));
    let w = Wifi::load(&store);
    let id = w.keep(None, source("rtsp://10.0.0.2/a", "one")).unwrap().0;
    let beside = w.keep(None, source("rtsp://10.0.0.2/b", "one")).unwrap().0;
    let other = w.keep(None, source("rtsp://10.0.0.3/a", "one")).unwrap().0;
    assert_ne!(other, id);
    // the same video with another login is the same camera; its neighbours on the same recorder
    // get the login too
    assert_eq!(
        w.keep(None, source("rtsp://10.0.0.2/a", "two")).unwrap(),
        (id.clone(), vec![beside.clone()])
    );
    assert!(w.keep(Some("k-gone".into()), source("rtsp://10.0.0.4/a", "x")).is_err());

    let again = Wifi::load(&store);
    let dir = {
        let kept = again.kept.lock().unwrap();
        assert_eq!(
            [&id, &beside, &other].map(|i| kept[i].source.login.password.as_str()),
            ["two", "two", "one"]
        );
        assert_eq!(
            (
                kept[&beside].source.view.as_str(),
                kept[&beside].source.small.as_deref()
            ),
            ("rtsp://10.0.0.2/b", Some("rtsp://10.0.0.2/b-small"))
        );
        kept[&id].dir.clone()
    };
    let mode = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
    assert_eq!((mode(&dir), mode(&dir.join(FILE))), (0o700, 0o600));
    again.remove(&id).await;
    assert!(!dir.exists());
    assert_eq!(Wifi::load(&store).list().len(), 2);
    std::fs::remove_dir_all(store).unwrap();
}
