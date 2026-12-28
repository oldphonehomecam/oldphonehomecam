//! The sign on the home computer's bar (`homecamd-tray`, docs/design/SYSTEM.md §18): a tray icon
//! (`StatusNotifierItem`) that is red while this computer's webcam records, neutral while only the
//! home runs here, amber when the home isn't running; its menu stops and starts the webcam in one
//! click and opens the home's page. A notification says when the webcam starts, with "Stop".
//! It reads the webcam's state from systemd (`homecam-camera.service`) and the home's from the
//! home computer's `/api/status`.

use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use ksni::menu::StandardItem;
use ksni::{Icon, MenuItem, Status, ToolTip, Tray, TrayMethods};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};

const CAMERA_UNIT: &str = "homecam-camera.service";

/// What the tray shows.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct State {
    /// this computer's webcam: None if it isn't set up here, else whether it is on
    pub camera: Option<bool>,
    /// the home, as the home computer says: None if the home computer doesn't answer
    pub home: Option<Home>,
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Home {
    pub name: String,
    pub cameras: u64,
    pub online: u64,
    pub waiting: u64,
    /// this computer keeps a copy; another one of the home is in charge
    pub spare: bool,
}

pub struct Sign {
    pub state: State,
    /// the webcam's name (`CAMERA_NAME`)
    pub camera_name: String,
    /// the home's page on this computer
    pub page: String,
}

/// "Kitchen camera", or "This computer's camera" when it has no name.
fn camera_label(name: &str) -> String {
    format!("{} camera", if name.is_empty() { "This computer's" } else { name })
}

impl Sign {
    fn camera(&self) -> String {
        camera_label(&self.camera_name)
    }

    /// The first line: what matters most.
    fn headline(&self) -> String {
        match (self.state.camera, &self.state.home) {
            (Some(true), _) => format!("● {} is on", self.camera()),
            (_, None) => "homecam isn't running".into(),
            (Some(false), _) => format!("{} is off", self.camera()),
            (None, Some(h)) => format!("homecam · {}", h.name),
        }
    }

    /// The home in one line.
    fn home_line(&self) -> String {
        let Some(h) = &self.state.home else { return "The home's page doesn't answer on this computer.".into() };
        if h.spare {
            return format!("{} · spare computer", h.name);
        }
        let cameras = match (h.online, h.cameras) {
            (_, 0) => "no cameras yet".to_string(),
            (1, 1) => "1 camera online".into(),
            (k, n) if k == n => format!("{n} cameras online"),
            (k, n) => format!("{k} of {n} cameras online"),
        };
        let waiting = match h.waiting {
            0 => String::new(),
            1 => ", 1 waiting to join".into(),
            w => format!(", {w} waiting to join"),
        };
        format!("{} · {cameras}{waiting}", h.name)
    }
}

impl Tray for Sign {
    fn id(&self) -> String {
        "homecam".into()
    }
    fn title(&self) -> String {
        "homecam".into()
    }
    fn status(&self) -> Status {
        Status::Active
    }
    fn icon_pixmap(&self) -> Vec<Icon> {
        let look = match (self.state.camera, &self.state.home) {
            (Some(true), _) => Look::Recording,
            (_, None) => Look::Down,
            _ => Look::Running,
        };
        [22, 32, 64].map(|s| icon(look, s)).into()
    }
    fn tool_tip(&self) -> ToolTip {
        ToolTip { title: self.headline(), description: self.home_line(), ..Default::default() }
    }
    fn activate(&mut self, _x: i32, _y: i32, _xdg_token: Option<String>) {
        open(&self.page);
    }
    fn menu(&self) -> Vec<MenuItem<Self>> {
        let mut m: Vec<MenuItem<Self>> = vec![StandardItem { label: self.headline(), enabled: false, ..Default::default() }.into()];
        if let Some(on) = self.state.camera {
            let (label, verb) = if on { ("Stop camera", "stop") } else { ("Start camera", "start") };
            m.push(
                StandardItem {
                    label: label.into(),
                    activate: Box::new(move |s: &mut Self, _| {
                        systemctl(verb);
                        s.state.camera = Some(!on);
                    }),
                    ..Default::default()
                }
                .into(),
            );
        }
        m.push(MenuItem::Separator);
        m.push(StandardItem { label: self.home_line(), enabled: false, ..Default::default() }.into());
        m.push(StandardItem { label: "Open the home's page".into(), enabled: self.state.home.is_some(), activate: Box::new(|s: &mut Self, _| open(&s.page)), ..Default::default() }.into());
        m
    }
}

/// Run the sign until killed: read the state every 2 s (5 s when no local webcam is set up),
/// and say when the webcam starts.
pub async fn run(camera_name: String, port: u16) -> Result<(), String> {
    let has_camera = !camera_name.is_empty();
    let every = Duration::from_secs(if has_camera { 2 } else { 5 });
    let page = format!("http://localhost:{port}/");
    let sign = Sign { state: read(port, has_camera).await, camera_name: camera_name.clone(), page };
    // the bar may come up after this service: wait for it rather than fail
    let handle = sign.assume_sni_available(true).spawn().await.map_err(|e| e.to_string())?;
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

async fn read(port: u16, has_camera: bool) -> State {
    State { camera: if has_camera { camera_state() } else { None }, home: home(port).await }
}

/// The webcam's unit: None if it isn't installed here.
fn camera_state() -> Option<bool> {
    let out = Command::new("systemctl").args(["--user", "show", CAMERA_UNIT, "-p", "LoadState", "-p", "ActiveState", "--value"]).output().ok()?;
    let out = String::from_utf8_lossy(&out.stdout);
    let mut lines = out.lines();
    let (load, active) = (lines.next()?, lines.next()?);
    (load == "loaded").then_some(matches!(active, "active" | "activating" | "reloading"))
}

/// The home computer's `/api/status` on this computer (plain HTTP/1.0, one request).
async fn home(port: u16) -> Option<Home> {
    let get = async {
        let mut s = tokio::net::TcpStream::connect(("127.0.0.1", port)).await.ok()?;
        s.write_all(b"GET /api/status HTTP/1.0\r\nHost: localhost\r\n\r\n").await.ok()?;
        let mut buf = Vec::new();
        s.read_to_end(&mut buf).await.ok()?;
        let text = String::from_utf8_lossy(&buf);
        let (head, body) = text.split_once("\r\n\r\n")?;
        if !head.starts_with("HTTP/1.1 200") && !head.starts_with("HTTP/1.0 200") {
            return None;
        }
        let v: serde_json::Value = serde_json::from_str(body).ok()?;
        Some(Home { name: v["name"].as_str()?.to_string(), cameras: v["cameras"].as_u64()?, online: v["online"].as_u64()?, waiting: v["waiting"].as_u64()?, spare: v["in_charge"] == false })
    };
    tokio::time::timeout(Duration::from_secs(2), get).await.ok().flatten()
}

fn systemctl(verb: &str) {
    let _ = Command::new("systemctl").args(["--user", verb, CAMERA_UNIT]).spawn();
}

fn open(url: &str) {
    let _ = Command::new("xdg-open").arg(url).spawn();
}

/// "Kitchen camera is on", with "Stop camera" (which stops it). `notify-send` prints the
/// notification's id (kept in `shown`), then, once it closes, the action chosen, if any.
fn notify_on(camera_name: &str, shown: Arc<Mutex<Option<u32>>>) {
    let title = format!("{} is on", camera_label(camera_name));
    let child = tokio::process::Command::new("notify-send")
        .args(["--app-name=homecam", "--icon=camera-web", "--print-id", "--action=stop=Stop camera", &title, "It records a video when something moves. The red dot on the bar shows it's on."])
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

fn close_notification(id: u32) {
    let _ = Command::new("busctl")
        .args(["--user", "call", "org.freedesktop.Notifications", "/org/freedesktop/Notifications", "org.freedesktop.Notifications", "CloseNotification", "u", &id.to_string()])
        .spawn();
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Look {
    /// a red dot
    Recording,
    /// a grey ring
    Running,
    /// an amber ring
    Down,
}

/// The icon at `size` px: ARGB32, big-endian, drawn with soft edges.
fn icon(look: Look, size: i32) -> Icon {
    let (rgb, filled) = match look {
        Look::Recording => ([0xe5, 0x48, 0x4d], true),
        Look::Running => ([0xb4, 0xb8, 0xc0], false),
        Look::Down => ([0xf5, 0xa5, 0x24], false),
    };
    #[allow(clippy::cast_precision_loss)]
    let n = size as f32;
    let (c, r, w) = (n / 2.0, n * 0.36, n * 0.11);
    let mut data = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            #[allow(clippy::cast_precision_loss)]
            let d = (x as f32 + 0.5 - c).hypot(y as f32 + 0.5 - c);
            // coverage: inside the disc, or within the ring's band, with a 1 px soft edge
            let edge = if filled { r - d } else { w / 2.0 - (d - (r - w / 2.0)).abs() };
            let a = (edge + 0.5).clamp(0.0, 1.0);
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            data.extend([(a * 255.0).round() as u8, rgb[0], rgb[1], rgb[2]]);
        }
    }
    Icon { width: size, height: size, data }
}

const TRAY_USAGE: &str = "usage:
  homecamd-tray
      the tray icon of this computer's homecam. Environment: HTTP_ADDR (the home computer's port on
      this computer, e.g. 0.0.0.0:8766) and CAMERA_NAME (this computer's webcam, if it has one)";

/// Command-line entrypoint for the `tray` role (invoked by `homecamd-tray` and `homecamd tray`).
pub fn cli_main(args: &[String]) {
    use crate::common::cli::{die, opt_env};
    if !args.is_empty() {
        die(TRAY_USAGE);
    }
    let port = opt_env("HTTP_ADDR").and_then(|a| a.rsplit(':').next().and_then(|p| p.parse().ok())).unwrap_or(8766);
    let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().expect("tokio runtime");
    if let Err(e) = rt.block_on(run(opt_env("CAMERA_NAME").unwrap_or_default(), port)) {
        die(&format!("no tray on this desktop: {e}"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sign(camera: Option<bool>, home: Option<Home>) -> Sign {
        Sign { state: State { camera, home }, camera_name: "Kitchen".into(), page: String::new() }
    }

    fn flat(online: u64, cameras: u64, waiting: u64) -> Home {
        Home { name: "Our flat".into(), cameras, online, waiting, spare: false }
    }

    #[test]
    fn words() {
        assert_eq!(sign(Some(true), Some(flat(1, 2, 0))).headline(), "● Kitchen camera is on");
        assert_eq!(sign(Some(true), None).headline(), "● Kitchen camera is on");
        assert_eq!(sign(Some(false), None).headline(), "homecam isn't running");
        assert_eq!(sign(Some(false), Some(flat(0, 0, 0))).headline(), "Kitchen camera is off");
        assert_eq!(sign(None, Some(flat(0, 0, 0))).headline(), "homecam · Our flat");
        assert_eq!(sign(None, Some(flat(2, 2, 1))).home_line(), "Our flat · 2 cameras online, 1 waiting to join");
        assert_eq!(sign(None, Some(flat(1, 3, 0))).home_line(), "Our flat · 1 of 3 cameras online");
        assert_eq!(sign(None, Some(flat(0, 0, 0))).home_line(), "Our flat · no cameras yet");
    }

    #[test]
    fn icons() {
        let i = icon(Look::Recording, 32);
        assert_eq!(i.data.len(), 32 * 32 * 4);
        // the middle is solid red, the corner clear
        let px = |x: usize, y: usize| &i.data[(y * 32 + x) * 4..(y * 32 + x) * 4 + 4];
        assert_eq!(px(16, 16), [255, 0xe5, 0x48, 0x4d]);
        assert_eq!(px(0, 0)[0], 0);
        // a ring is clear in the middle
        let r = icon(Look::Running, 32);
        assert_eq!(r.data[(16 * 32 + 16) * 4], 0);
    }
}
