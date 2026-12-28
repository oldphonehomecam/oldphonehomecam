//! Ready-made cameras on the home's network (Wi-Fi cameras, recorders): the owner adds one at home,
//! with its login, and this computer records it from then on. Each has its own recorder, the same
//! program as for a webcam (`homecamd-camera`), so that one that fails takes nothing with it; to the
//! home it's a camera like the others.
//!
//! Their logins stay on this computer: `<store>/wifi-cameras/<camera>/`, readable by its user only.
//! They never go to the server, nor to the home's other computers.

use std::collections::HashMap;
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use base64::prelude::{Engine, BASE64_STANDARD};
use domain::{WifiCamera, WifiFound, WifiLogin, WifiLook, WifiTrouble, WifiView};
use protocol::WifiAct;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::sync::watch;
use tokio::task::JoinHandle;

use super::files::percent_decode;
use super::onvif;
use super::this_computer::ThisComputer;
use crate::common::marks::{approved_key, removed_key};
use crate::common::rtsp::{self, Source};
use crate::common::{auth, now_ms};

/// The file of one, in its folder.
const FILE: &str = "camera.json";
const MOST: usize = 32;
/// Where the video is on cameras that don't say (not ONVIF, or with it off): Tapo, Reolink,
/// Hikvision, Dahua, Foscam, others.
/// Each with its small one, where makers give both.
const USUAL: [(&str, Option<&str>); 7] = [
    ("/stream1", Some("/stream2")),
    ("/h264Preview_01_main", Some("/h264Preview_01_sub")),
    ("/Streaming/Channels/101", Some("/Streaming/Channels/102")),
    ("/camera/realmonitor?channel=1&subtype=0", Some("/camera/realmonitor?channel=1&subtype=1")),
    ("/videoMain", Some("/videoSub")),
    ("/live/ch00_0", Some("/live/ch00_1")),
    ("/", None),
];

struct Kept {
    dir: PathBuf,
    source: Source,
    trouble: Option<WifiTrouble>,
    recorder: Option<Recorder>,
}

/// Dropping the sender stops it.
type Recorder = (watch::Sender<()>, JoinHandle<()>);

#[derive(Default)]
pub(super) struct Wifi {
    dir: PathBuf,
    /// by camera id
    kept: Mutex<HashMap<String, Kept>>,
}

impl Wifi {
    /// The ones added before, in the home's folder.
    pub(super) fn load(store: &Path) -> Self {
        let dir = store.join("wifi-cameras");
        let mut kept = HashMap::new();
        for d in std::fs::read_dir(&dir).into_iter().flatten().flatten().map(|e| e.path()) {
            if !d.join(FILE).exists() {
                continue;
            }
            match Source::load(&d.join(FILE)).and_then(|s| Ok((recorder::camera_id(&d)?, s))) {
                Ok((id, source)) => {
                    kept.insert(id, Kept { dir: d, source, trouble: None, recorder: None });
                }
                Err(e) => eprintln!("homecamd: a Wi-Fi camera's settings: {e}"),
            }
        }
        Self { dir, kept: Mutex::new(kept) }
    }

    /// What's wrong with a camera, if it's one of these and gives no video.
    pub(super) fn trouble(&self, camera: &str) -> Option<WifiTrouble> {
        self.kept.lock().expect("wifi lock").get(camera)?.trouble
    }

    fn list(&self) -> Vec<WifiCamera> {
        let kept = self.kept.lock().expect("wifi lock");
        kept.iter()
            .map(|(id, k)| WifiCamera {
                camera: id.clone(),
                address: rtsp::parts(&k.source.view).map_or_default(|p| p.0.to_string()),
                view: k.source.view.clone(),
                size: k.source.size,
                login_name: k.source.login.login_name.clone(),
                trouble: k.trouble,
            })
            .collect()
    }

    /// Keep one: `None` for a new camera. Its id, and the others that got its new login with it: the
    /// cameras of one recorder share theirs.
    fn keep(&self, camera: Option<String>, source: Source) -> Result<(String, Vec<String>), String> {
        let mut kept = self.kept.lock().expect("wifi lock");
        // the same video again is the same camera, with a new login
        let known = camera.or_else(|| kept.iter().find(|(_, k)| k.source.view == source.view).map(|(id, _)| id.clone()));
        if let Some(id) = known {
            let old = kept.get(&id).ok_or("the home doesn't have this Wi-Fi camera any more")?.source.clone();
            let host = |view: &str| rtsp::parts(view).map(|p| p.0.to_string());
            let mut others = vec![];
            for (other, k) in kept.iter_mut() {
                let new = if *other == id {
                    // a new login for the same video: its small one is still where it was
                    let small = source.small.clone().or_else(|| old.small.clone().filter(|_| old.view == source.view));
                    Source { small, ..source.clone() }
                } else if old.login != source.login && k.source.login == old.login && host(&k.source.view) == host(&old.view) {
                    others.push(other.clone());
                    Source { login: source.login.clone(), ..k.source.clone() }
                } else {
                    continue;
                };
                write_private(&k.dir.join(FILE), &new).map_err(|e| e.to_string())?;
                (k.source, k.trouble) = (new, None);
            }
            return Ok((id, others));
        }
        if kept.len() >= MOST {
            return Err(format!("this home has {MOST} Wi-Fi cameras already"));
        }
        let dir = self.dir.join(&auth::token()[..12]);
        platform::private_dir(&dir).map_err(|e| e.to_string())?;
        let id = recorder::camera_id(&dir)?;
        write_private(&dir.join(FILE), &source).map_err(|e| e.to_string())?;
        kept.insert(id.clone(), Kept { dir, source, trouble: None, recorder: None });
        Ok((id, vec![]))
    }

    /// The owner removed it: no recorder, and no login kept.
    pub(super) async fn remove(&self, camera: &str) {
        let Some(k) = self.kept.lock().expect("wifi lock").remove(camera) else { return };
        // at once: a crash meanwhile must not bring it back
        let _ = std::fs::remove_file(k.dir.join(FILE));
        stop(k.recorder).await;
        // its own folder, made by `keep`
        if k.dir.parent() == Some(&self.dir) {
            let _ = std::fs::remove_dir_all(&k.dir);
        }
    }
}

/// Written whole, for this user's eyes only.
fn write_private(file: &Path, source: &Source) -> std::io::Result<()> {
    let part = file.with_extension("part");
    platform::write_private(&part, &serde_json::to_vec(source).expect("a source serializes"))?;
    std::fs::rename(part, file)
}

async fn stop(recorder: Option<Recorder>) {
    if let Some((tell, done)) = recorder {
        drop(tell);
        let _ = done.await;
    }
}

/// The recorders of all the home has.
pub(super) fn start_all(computer: &Arc<ThisComputer>) {
    let ids: Vec<String> = computer.wifi.kept.lock().expect("wifi lock").keys().cloned().collect();
    for id in ids {
        start(computer, &id);
    }
}

/// Start one's recorder (its last one is stopped).
fn start(computer: &Arc<ThisComputer>, id: &str) {
    // cameras here send to this computer's own page, which knows who is in charge of the home
    let Some(http) = computer.serves.0 else { return eprintln!("homecamd: Wi-Fi cameras need the page at HTTP_ADDR") };
    let ip = if http.ip().is_unspecified() { IpAddr::from([127, 0, 0, 1]) } else { http.ip() };
    let to = format!("http://{ip}:{}", http.port());
    let mut kept = computer.wifi.kept.lock().expect("wifi lock");
    let Some(k) = kept.get_mut(id) else { return };
    let (tell, told) = watch::channel(());
    let last = k.recorder.take();
    let recording = record(computer.clone(), id.to_string(), k.dir.clone(), to, told);
    // one at a time: they'd share the folder
    k.recorder = Some((
        tell,
        tokio::spawn(async move {
            stop(last).await;
            recording.await;
        }),
    ));
}

/// Keep a camera's recorder running, and note what it says is wrong with the camera, until told to
/// stop.
async fn record(computer: Arc<ThisComputer>, id: String, dir: PathBuf, to: String, mut told: watch::Receiver<()>) {
    let Some((program, sub)) = crate::common::role_command("camera") else {
        return eprintln!("homecamd: homecamd-camera isn't next to this program: Wi-Fi cameras need it");
    };
    loop {
        let mut cmd = tokio::process::Command::new(&program);
        if let Some(sub) = sub {
            cmd.arg(sub);
        }
        cmd.env_remove("COMPUTER_TOKEN").env("COMPUTER_URL", &to).env("CAMERA_NAME", "Wi-Fi camera").env("CAMERA_DIR", &dir).env("WIFI_CAMERA", dir.join(FILE)).env("SPEAKER", "off");
        // it ends when its input closes: when it's told to stop, and with this program, however that ends
        cmd.env("END_WITH_PARENT", "1").stdin(Stdio::piped()).stdout(Stdio::piped()).kill_on_drop(true);
        match cmd.spawn() {
            Ok(mut child) => {
                let mut lines = BufReader::new(child.stdout.take().expect("a piped output")).lines();
                loop {
                    tokio::select! {
                        line = lines.next_line() => match line {
                            Ok(Some(l)) => if let Ok(t) = serde_json::from_str::<Option<WifiTrouble>>(&l) { note(&computer, &id, t).await },
                            _ => break,
                        },
                        _ = told.changed() => {
                            drop(child.stdin.take());
                            // it sends what it has left, or is killed as it goes out of view
                            let _ = tokio::time::timeout(Duration::from_secs(5), child.wait()).await;
                            return;
                        }
                    }
                }
                let _ = child.wait().await;
                eprintln!("homecamd: the recorder of Wi-Fi camera {id} ended; starting it again in 5 s");
            }
            Err(e) => eprintln!("homecamd: {}: {e}", program.display()),
        }
        tokio::select! {
            () = tokio::time::sleep(Duration::from_secs(5)) => {}
            _ = told.changed() => return,
        }
    }
}

/// A camera without video counts as offline, whatever its recorder says.
async fn note(computer: &ThisComputer, id: &str, trouble: Option<WifiTrouble>) {
    let was = {
        let mut kept = computer.wifi.kept.lock().expect("wifi lock");
        let Some(k) = kept.get_mut(id) else { return };
        std::mem::replace(&mut k.trouble, trouble)
    };
    if was == trouble {
        return;
    }
    match trouble {
        Some(t) => {
            eprintln!("homecamd: Wi-Fi camera {id} gives no video ({t:?})");
            if was.is_none() {
                let mut st = computer.store.lock().expect("store lock");
                if let Some(c) = st.camera(&computer.home_id, id).ok().flatten() {
                    let _ = st.upsert_camera(&computer.home_id, id, &c.name, None, Some(now_ms()));
                }
            }
        }
        None => eprintln!("homecamd: Wi-Fi camera {id} gives video again"),
    }
    computer.health_changed.notify_one();
    computer.announce_cameras().await;
}

/// What the owner asked, at home.
pub(super) async fn act(computer: &Arc<ThisComputer>, what: WifiAct) -> Result<serde_json::Value, String> {
    let json = |v: serde_json::Result<serde_json::Value>| v.map_err(|e| e.to_string());
    match what {
        WifiAct::Find => {
            let found = onvif::find(computer.lan_ip()).await.map_err(|e| format!("this computer couldn't ask the network: {e}"))?;
            let have = computer.wifi.list();
            let mut found: Vec<WifiFound> = found
                .into_iter()
                .map(|f| {
                    let host = f.address.split(':').next().unwrap_or("");
                    WifiFound { added: have.iter().any(|w| w.address == host), address: f.address, name: f.name }
                })
                .collect();
            found.sort_by(|a, b| (a.added, &a.name, &a.address).cmp(&(b.added, &b.name, &b.address)));
            json(serde_json::to_value(found))
        }
        WifiAct::Look { address, login } => json(serde_json::to_value(look(&address, &login).await?)),
        WifiAct::List => json(serde_json::to_value(computer.wifi.list())),
        WifiAct::Add { view, small, size, login, name, camera } => {
            let name = name.trim();
            if name.is_empty() || name.chars().count() > 60 {
                return Err("give the camera a name of 1 to 60 characters".into());
            }
            let (host, ..) = rtsp::parts(&view).ok_or("that isn't a camera's address")?;
            at_home(host).await?;
            if small.as_deref().is_some_and(|s| rtsp::parts(s).is_none_or(|p| p.0 != host)) {
                return Err("that isn't the same camera's address".into());
            }
            if !(16..=16384).contains(&size.0) || !(16..=16384).contains(&size.1) {
                return Err("that isn't a camera's picture".into());
            }
            let again = camera.is_some();
            let (id, others) = computer.wifi.keep(camera, Source { view, small, size, login })?;
            {
                // the owner adds it: nothing left to approve
                let mut st = computer.store.lock().expect("store lock");
                let known = st.camera(&computer.home_id, &id).ok().flatten();
                if known.is_none() || !again {
                    st.upsert_camera(&computer.home_id, &id, name, None, Some(now_ms())).map_err(|e| e.to_string())?;
                }
                let _ = st.delete_key(&removed_key(&id));
                st.set(&approved_key(&id), "1").map_err(|e| e.to_string())?;
            }
            for id in others.iter().chain([&id]) {
                start(computer, id);
            }
            computer.announce_cameras().await;
            Ok(serde_json::Value::String(id))
        }
    }
}

/// Only a camera at home: this computer isn't a way to reach the rest of the internet.
async fn at_home(host: &str) -> Result<(), String> {
    let found = tokio::time::timeout(Duration::from_secs(5), tokio::net::lookup_host((host, 554))).await;
    let Ok(Ok(found)) = found else { return Err("no camera has that name on this network".into()) };
    let all: Vec<IpAddr> = found.map(|a| a.ip()).collect();
    let near = |ip: &IpAddr| match ip {
        IpAddr::V4(v) => v.is_private() || v.is_link_local() || v.is_loopback(),
        IpAddr::V6(v) => v.is_loopback() || v.is_unique_local() || v.is_unicast_link_local(),
    };
    if all.is_empty() || !all.iter().all(near) {
        return Err("that address isn't on your home network".into());
    }
    Ok(())
}

/// What the owner typed, or one found: a host with maybe a port, or a video's whole address.
async fn look(address: &str, login: &WifiLogin) -> Result<WifiLook, String> {
    let address = address.trim();
    let none = |t| Ok(WifiLook { views: vec![], trouble: Some(t) });
    if address.starts_with("rtsp://") {
        // often copied with its login inside
        let (inside, bare) = split_login(address);
        let login = if login.login_name.is_empty() { inside.unwrap_or_else(|| login.clone()) } else { login.clone() };
        let (host, ..) = rtsp::parts(&bare).ok_or("that isn't a camera's address")?;
        at_home(host).await?;
        return Ok(match picture(&bare, &login).await {
            Ok((size, picture)) => WifiLook { views: vec![WifiView { view: bare, small: None, name: String::new(), size, picture }], trouble: None },
            Err(t) => WifiLook { views: vec![], trouble: Some(t) },
        });
    }
    let as_view = format!("rtsp://{address}");
    let (host, port, path) = rtsp::parts(&as_view).ok_or("that isn't a camera's address")?;
    if !path.is_empty() {
        return Err("type only the camera's address, like 192.168.1.30, or its whole rtsp:// address".into());
    }
    at_home(host).await?;
    let port = address.contains(':').then_some(port);
    match onvif::streams(host, port, login).await {
        Some(Ok(streams)) if !streams.is_empty() => {
            // a recorder's pictures, a few at a time
            let (mut views, mut trouble) = (vec![], None);
            for some in streams.chunks(4) {
                let looks = futures_util::future::join_all(some.iter().map(|s| picture(&s.view, login))).await;
                for (s, r) in some.iter().zip(looks) {
                    match r {
                        Ok((size, picture)) => views.push(WifiView { view: s.view.clone(), small: s.small.clone(), name: s.name.clone(), size, picture }),
                        Err(t) => trouble = Some(t),
                    }
                }
            }
            return Ok(WifiLook { trouble: trouble.filter(|_| views.is_empty()), views });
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
                return Ok(WifiLook { views: vec![WifiView { view, small, name: String::new(), size, picture: shown }], trouble: None });
            }
            Err(WifiTrouble::NoVideo) => last = WifiTrouble::NoVideo,
            Err(t) => return none(t),
        }
    }
    none(last)
}

/// `rtsp://login_name:password@host/…` in its two parts.
fn split_login(view: &str) -> (Option<WifiLogin>, String) {
    let rest = view.strip_prefix("rtsp://").unwrap_or(view);
    let end = rest.find('/').unwrap_or(rest.len());
    let Some(at) = rest[..end].rfind('@') else { return (None, view.to_string()) };
    let plain = |s: &str| percent_decode(s).unwrap_or_else(|| s.to_string());
    let (login_name, password) = rest[..at].split_once(':').unwrap_or((&rest[..at], ""));
    (Some(WifiLogin { login_name: plain(login_name), password: plain(password) }), format!("rtsp://{}", &rest[at + 1..]))
}

/// The first picture of a video, small enough for the page (a JPEG, base64), and the video's size.
async fn picture(view: &str, login: &WifiLogin) -> Result<((u32, u32), String), WifiTrouble> {
    let list = rtsp::list(view, login).map_err(|_| WifiTrouble::NoVideo)?;
    let mut cmd = tokio::process::Command::new(std::env::var("FFMPEG").unwrap_or_else(|_| "ffmpeg".into()));
    cmd.args(["-hide_banner", "-loglevel", "warning", "-nostdin"]).args(rtsp::args(true));
    // the size comes with the second output, on the messages: "#dimensions 0: 1920x1080"
    cmd.args(["-filter_complex", "[0:v]split=2[a][b];[a]scale='min(640,iw)':-2:out_range=full,format=yuvj420p[small]"]);
    cmd.args(["-map", "[small]", "-frames:v", "1", "-c:v", "mjpeg", "-q:v", "5", "-f", "mjpeg", "pipe:1", "-map", "[b]", "-frames:v", "1", "-f", "framecrc", "pipe:2"]);
    let child = cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).kill_on_drop(true).spawn();
    let mut child = child.map_err(|e| {
        eprintln!("homecamd: ffmpeg: {e}");
        WifiTrouble::NoVideo
    })?;
    let (mut to, mut out, mut err) = (child.stdin.take().expect("a pipe"), child.stdout.take().expect("a pipe"), child.stderr.take().expect("a pipe"));
    let all = tokio::time::timeout(Duration::from_secs(20), async {
        let _ = to.write_all(list.as_bytes()).await;
        drop(to);
        let (mut jpeg, mut said) = (vec![], vec![]);
        let _ = tokio::join!(out.read_to_end(&mut jpeg), err.read_to_end(&mut said));
        let _ = child.wait().await;
        (jpeg, String::from_utf8_lossy(&said).into_owned())
    });
    let Ok((jpeg, said)) = all.await else { return Err(WifiTrouble::Away) };
    let size = said.lines().find_map(|l| {
        let (w, h) = l.strip_prefix("#dimensions 0: ")?.split_once('x')?;
        Some((w.parse().ok()?, h.trim().parse().ok()?))
    });
    match size {
        Some(size) if !jpeg.is_empty() => Ok((size, BASE64_STANDARD.encode(jpeg))),
        _ => Err(said.lines().find_map(rtsp::trouble).unwrap_or(WifiTrouble::NoVideo)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn source(view: &str, password: &str) -> Source {
        Source { view: view.into(), small: Some(format!("{view}-small")), size: (1280, 720), login: WifiLogin { login_name: "me".into(), password: password.into() } }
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
        assert_eq!(w.keep(None, source("rtsp://10.0.0.2/a", "two")).unwrap(), (id.clone(), vec![beside.clone()]));
        assert!(w.keep(Some("k-gone".into()), source("rtsp://10.0.0.4/a", "x")).is_err());

        let again = Wifi::load(&store);
        let dir = {
            let kept = again.kept.lock().unwrap();
            assert_eq!([&id, &beside, &other].map(|i| kept[i].source.login.password.as_str()), ["two", "two", "one"]);
            assert_eq!((kept[&beside].source.view.as_str(), kept[&beside].source.small.as_deref()), ("rtsp://10.0.0.2/b", Some("rtsp://10.0.0.2/b-small")));
            kept[&id].dir.clone()
        };
        let mode = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
        assert_eq!((mode(&dir), mode(&dir.join(FILE))), (0o700, 0o600));
        again.remove(&id).await;
        assert!(!dir.exists());
        assert_eq!(Wifi::load(&store).list().len(), 2);
        std::fs::remove_dir_all(store).unwrap();
    }

    #[tokio::test]
    async fn only_cameras_at_home() {
        assert!(at_home("192.168.1.30").await.is_ok());
        assert!(at_home("8.8.8.8").await.is_err());
        assert!(look("8.8.8.8", &WifiLogin::default()).await.is_err());
        assert!(look("http://192.168.1.30/", &WifiLogin::default()).await.is_err());
        assert!(look("rtsp://1.1.1.1/x", &WifiLogin::default()).await.is_err());
    }

    #[test]
    fn a_whole_address_brings_its_login() {
        let (l, v) = split_login("rtsp://me:a%40b@10.0.0.2:554/s?u=x@y");
        assert_eq!((l.unwrap(), v.as_str()), (WifiLogin { login_name: "me".into(), password: "a@b".into() }, "rtsp://10.0.0.2:554/s?u=x@y"));
        assert_eq!(split_login("rtsp://10.0.0.2/s"), (None, "rtsp://10.0.0.2/s".into()));
    }
}
