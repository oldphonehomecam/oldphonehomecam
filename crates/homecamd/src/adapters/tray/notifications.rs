//! The notification while the webcam is on.

use std::process::Command;
use std::sync::{Arc, Mutex};

use tokio::io::{AsyncBufReadExt, BufReader};

use crate::adapters::tray::desktop::systemctl;
use crate::models::sign::camera_label;

/// "Kitchen camera is on", with "Stop camera" (which stops it). `notify-send` prints the
/// notification's id (kept in `shown`), then, once it closes, the action chosen, if any.
pub(crate) fn notify_on(camera_name: &str, shown: Arc<Mutex<Option<u32>>>) {
    let title = format!("{} is on", camera_label(camera_name));
    let child = tokio::process::Command::new("notify-send")
        .args([
            "--app-name=homecam",
            "--icon=camera-web",
            "--print-id",
            "--action=stop=Stop camera",
            &title,
            "It records a video when something moves. The red dot on the bar shows it's on.",
        ])
        .stdout(std::process::Stdio::piped())
        .spawn();
    let Ok(mut child) = child else { return };
    let Some(out) = child.stdout.take() else { return };
    tokio::spawn(async move {
        let mut lines = BufReader::new(out).lines();
        if let Ok(Some(id)) = lines.next_line().await {
            *shown.lock().expect("notification lock") = id.trim().parse().ok();
        }
        while let Ok(Some(l)) = lines.next_line().await {
            if l.trim() == "stop" {
                systemctl("stop");
            }
        }
        let _ = child.wait().await;
    });
}

pub(crate) fn close_notification(id: u32) {
    let _ = Command::new("busctl")
        .args([
            "--user",
            "call",
            "org.freedesktop.Notifications",
            "/org/freedesktop/Notifications",
            "org.freedesktop.Notifications",
            "CloseNotification",
            "u",
            &id.to_string(),
        ])
        .spawn();
}
