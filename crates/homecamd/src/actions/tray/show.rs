//! Shows the sign, and keeps it up to date.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use ksni::TrayMethods;

use crate::adapters::tray::desktop::camera_state;
use crate::adapters::tray::home_status::home;
use crate::adapters::tray::notifications::{close_notification, notify_on};
use crate::models::sign::{Sign, State};

/// Run the sign until killed: read the state every 2 s (5 s when no local webcam is set up),
/// and say when the webcam starts.
pub async fn run(camera_name: String, port: u16) -> Result<(), String> {
    let has_camera = !camera_name.is_empty();
    let every = Duration::from_secs(if has_camera { 2 } else { 5 });
    let page = format!("http://localhost:{port}/");
    let sign = Sign {
        state: read(port, has_camera).await,
        camera_name: camera_name.clone(),
        page,
    };
    // the bar may come up after this service: wait for it rather than fail
    let handle = sign
        .assume_sni_available(true)
        .spawn()
        .await
        .map_err(|e| e.to_string())?;
    let mut was_on = false;
    // the open "is on" notification, closed once the camera stops (it would mislead)
    let shown = Arc::new(Mutex::new(None::<u32>));
    loop {
        let now = read(port, has_camera).await;
        let on = now.camera == Some(true);
        if on && !was_on {
            notify_on(&camera_name, shown.clone());
        } else if !on && was_on {
            let id = shown.lock().expect("notification lock").take();
            if let Some(id) = id {
                close_notification(id);
            }
        }
        was_on = on;
        handle
            .update(|s: &mut Sign| {
                if s.state != now {
                    s.state = now;
                }
            })
            .await;
        tokio::time::sleep(every).await;
    }
}

pub(crate) async fn read(port: u16, has_camera: bool) -> State {
    State {
        camera: if has_camera { camera_state() } else { None },
        home: home(port).await,
    }
}
