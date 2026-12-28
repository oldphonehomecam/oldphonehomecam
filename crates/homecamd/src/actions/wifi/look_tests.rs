//! Only cameras at home are asked.

use domain::WifiLogin;

use crate::actions::wifi::look::look;
use crate::adapters::wifi::at_home::at_home;

#[tokio::test]
async fn only_cameras_at_home() {
    assert!(at_home("192.168.1.30").await.is_ok());
    assert!(at_home("8.8.8.8").await.is_err());
    assert!(look("8.8.8.8", &WifiLogin::default()).await.is_err());
    assert!(look("http://192.168.1.30/", &WifiLogin::default()).await.is_err());
    assert!(look("rtsp://1.1.1.1/x", &WifiLogin::default()).await.is_err());
}
