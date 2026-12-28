//! Two computers in one home, as real programs on their own ports: joining by the code, the copy,
//! taking over, giving back, and being taken out (docs/ARCHITECTURE.md, Several home computers).

use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use domain::{Camera, CameraSettings, Health, Kind, Piece};
use futures_util::{SinkExt, StreamExt};
use homecamd::common::auth;
use homecamd::home::{run, Config, Join, Times};
use protocol::{Action, ComputerAct, Msg, Query, Role};
use recorder::DeviceKey;
use storage::db::{default_floor, disk_space, Store};
use tokio_tungstenite::tungstenite::Message;

const TIMES: Times = Times { beat: Duration::from_millis(200), dead: Duration::from_millis(1500), patience: Duration::from_millis(800) };

/// A computer running the home program: its own threads, so that stopping it stops everything.
struct Computer {
    dir: PathBuf,
    http: u16,
    https: u16,
    rt: Option<tokio::runtime::Runtime>,
}

fn port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port()
}

fn test_base_dir() -> PathBuf {
    let tmp = std::env::temp_dir();
    if disk_space(&tmp).is_ok_and(|(free, total)| free > default_floor(total)) {
        return tmp;
    }
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target")
}

impl Computer {
    fn new(name: &str) -> Self {
        let dir = test_base_dir().join(format!("homecamd-computers-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self { dir, http: port(), https: port(), rt: None }
    }

    fn start(&mut self, join: Option<u16>) {
        let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build().unwrap();
        let at = |p: u16| SocketAddr::from(([127, 0, 0, 1], p));
        let cfg = Config {
            store: self.dir.clone(),
            index: None,
            home_id: "home".into(),
            cloud: None,
            ca: None,
            http: Some(at(self.http)),
            https: Some(at(self.https)),
            web: None,
            names: None,
            public: None,
            acme: (String::new(), None),
            join: join.map_or(Join::Own, |p| Join::At(at(p))),
            times: TIMES,
        };
        rt.spawn(async move { run(cfg).await.map_err(|e| eprintln!("stopped: {e}")) });
        self.rt = Some(rt);
    }

    fn stop(&mut self) {
        self.rt.take().unwrap().shutdown_background();
        std::thread::sleep(Duration::from_millis(100));
    }

    fn store(&self) -> Store {
        Store::open(&self.dir).unwrap()
    }

    /// GET a path: status and body.
    async fn get(&self, path: &str) -> (u16, String) {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let Ok(mut s) = tokio::net::TcpStream::connect(("127.0.0.1", self.http)).await else { return (0, String::new()) };
        s.write_all(format!("GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nConnection: close\r\n\r\n", self.http).as_bytes()).await.unwrap();
        let mut raw = String::new();
        s.read_to_string(&mut raw).await.unwrap();
        (raw.split(' ').nth(1).unwrap().parse().unwrap(), raw)
    }

    async fn status(&self) -> serde_json::Value {
        let (_, raw) = self.get("/api/status").await;
        serde_json::from_str(raw.split("\r\n\r\n").nth(1).unwrap_or("null")).unwrap_or_default()
    }

    async fn in_charge(&self) -> bool {
        self.status().await["in_charge"] == true
    }

    async fn ws(&self) -> Option<Ws> {
        tokio_tungstenite::connect_async(format!("ws://127.0.0.1:{}/ws/view", self.http)).await.ok().map(|x| Ws(x.0))
    }

    /// A viewer logged in as the owner.
    async fn owner(&self) -> Ws {
        let mut ws = self.ws().await.expect("its page");
        ws.say(&Msg::Hello {
            role: Role::Viewer,
            version: protocol::VERSION,
            home_id: String::new(),
            camera: Some("viewer".into()),
            name: None,
            codecs: vec!["avc1".into()],
            key: None,
            fresh: false,
            talks: false,
        })
        .await;
        assert!(matches!(ws.hear().await, Msg::Welcome { .. }));
        ws.act(Action::Login { password: "a long password".into() }).await.expect("the owner's password");
        ws
    }

    async fn health(&self) -> Health {
        self.owner().await.ask(Query::Health { home_id: "home".into() }).await
    }
}

impl Drop for Computer {
    fn drop(&mut self) {
        if let Some(rt) = self.rt.take() {
            rt.shutdown_background();
        }
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

struct Ws(tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>);

impl Ws {
    async fn say(&mut self, m: &Msg) {
        self.0.send(Message::Text(m.to_json().into())).await.unwrap();
    }

    async fn hear(&mut self) -> Msg {
        loop {
            match tokio::time::timeout(Duration::from_secs(5), self.0.next()).await.expect("an answer").expect("open").expect("no error") {
                Message::Text(t) => return Msg::from_json(&t).unwrap(),
                Message::Close(_) => panic!("it hung up"),
                _ => {}
            }
        }
    }

    async fn reply(&mut self) -> Result<serde_json::Value, String> {
        loop {
            if let Msg::Reply { ok, error, data, .. } = self.hear().await {
                return if ok { Ok(data) } else { Err(error.unwrap_or_default()) };
            }
        }
    }

    async fn act(&mut self, action: Action) -> Result<serde_json::Value, String> {
        self.say(&Msg::Do { id: 1, action }).await;
        self.reply().await
    }

    async fn ask<T: serde::de::DeserializeOwned>(&mut self, query: Query) -> T {
        self.say(&Msg::Query { id: 1, query }).await;
        serde_json::from_value(self.reply().await.unwrap()).unwrap()
    }
}

/// A phone with its key.
struct Phone {
    key: DeviceKey,
}

impl Phone {
    fn new(dir: &Path) -> Self {
        Self { key: DeviceKey::load(&dir.join("phone.key")).unwrap() }
    }

    /// Connect; the answer to its proof.
    async fn connect(&self, c: &Computer) -> (Ws, Msg) {
        let mut ws = c.ws().await.expect("a computer in charge");
        ws.say(&Msg::Hello {
            role: Role::Camera,
            version: protocol::VERSION,
            home_id: "home".into(),
            camera: Some(self.key.id.clone()),
            name: Some("Porch".into()),
            codecs: vec![],
            key: Some(self.key.public.clone()),
            fresh: false,
            talks: false,
        })
        .await;
        let Msg::Challenge { nonce } = ws.hear().await else { panic!("a challenge") };
        ws.say(&Msg::Proof { sig: self.key.sign(&nonce).unwrap() }).await;
        let m = ws.hear().await;
        (ws, m)
    }

    /// Send a video of one chunk; its hash.
    async fn records(&self, ws: &mut Ws, start: i64) -> String {
        let id = format!("p{start}");
        let rec = serde_json::json!({ "id": id, "home_id": "home", "camera": self.key.id, "start": start, "end": start + 5000, "open": false, "rev": 1, "kind": "motion", "peak_pct": 5.0, "moving_frames": 9, "boxes": [] }).to_string();
        let chunk = format!("video of {start}").repeat(20_000);
        let mut last = String::new();
        for (kind, bytes) in [(Kind::Recording, rec.as_bytes()), (Kind::Chunk, chunk.as_bytes())] {
            let p = Piece::new("home", &self.key.id, kind, start, start + 2000, Some(&id), 1, bytes);
            last.clone_from(&p.hash);
            ws.say(&Msg::Have { pieces: vec![p.clone()] }).await;
            loop {
                match ws.hear().await {
                    Msg::Want { .. } => break,
                    Msg::Error { message } => panic!("{message}"),
                    _ => {}
                }
            }
            for f in protocol::piece_frames(&p.hash, bytes) {
                ws.0.send(Message::Binary(f.into())).await.unwrap();
            }
            while !matches!(ws.hear().await, Msg::Ack { .. }) {}
        }
        last
    }
}

async fn soon(what: &str, mut ok: impl AsyncFnMut() -> bool) {
    let t = Instant::now();
    while !ok().await {
        assert!(t.elapsed() < Duration::from_secs(12), "not in time: {what}");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    eprintln!("-- {what}: {} ms", t.elapsed().as_millis());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_spare_computer_joins_takes_over_and_gives_back() {
    let (mut main, mut spare) = (Computer::new("main"), Computer::new("spare"));
    {
        let mut st = main.store();
        st.set("owner", &auth::hash_password("a long password")).unwrap();
        st.set("home_name", "Home").unwrap();
    }
    main.start(None);
    soon("the only computer is in charge at once", async || main.in_charge().await).await;
    let phone = Phone::new(&main.dir);
    assert!(matches!(phone.connect(&main).await.1, Msg::Error { .. }), "waits for the owner");
    main.owner().await.act(Action::ApproveCamera { camera: phone.key.id.clone() }).await.unwrap();
    let (mut camera, m) = phone.connect(&main).await;
    assert!(matches!(m, Msg::Welcome { .. }));
    let day = 1_800_000_000_000;
    let first = phone.records(&mut camera, day).await;
    assert_eq!(main.health().await.computers, [], "nothing about computers with one");

    // one whose file is gone must not hold up the others
    let lost = phone.records(&mut camera, day - 60_000).await;
    {
        let st = main.store();
        let p = st.piece(&lost).unwrap().unwrap();
        std::fs::remove_file(main.dir.join("home").join(&p.camera).join(p.day_path()).join(p.file_name())).unwrap();
    }

    // --- joining: nothing until the owner compares the code
    // it was something else before: that must not come along
    spare.store().set("retention", r#"{"home_days":1}"#).unwrap();
    spare.store().set("owner", "another password").unwrap();
    spare.start(Some(main.https));
    soon("the spare shows a code", async || spare.status().await["joining"]["code"].is_string()).await;
    let code = spare.status().await["joining"]["code"].as_str().unwrap().to_string();
    let asks = main.health().await.computers.into_iter().find(|c| c.code.is_some()).expect("it asks");
    assert_eq!((asks.code.as_deref(), code.len()), (Some(code.as_str()), 4), "both show the same");
    assert!(!spare.in_charge().await && !spare.store().has(&first).unwrap(), "nothing before that");
    assert!(spare.ws().await.is_none(), "and no camera gets in there");
    let approve = |id: &str| Action::Computer { home_id: "home".into(), computer: id.into(), what: ComputerAct::Approve };
    main.owner().await.act(approve(&asks.id)).await.unwrap();

    // --- the copy, and what comes next
    soon("the spare has the recordings", async || spare.store().has(&first).unwrap()).await;
    let second = phone.records(&mut camera, day + 60_000).await;
    soon("and the new ones", async || spare.store().has(&second).unwrap()).await;
    let st = spare.store();
    assert_eq!(st.get("home_name").unwrap().as_deref(), Some("Home"));
    assert_eq!((st.get("retention").unwrap(), main.store().get("retention").unwrap()), (None, None), "none of its old settings");
    assert!(st.get(&format!("camera_ok:{}", phone.key.id)).unwrap().is_some());
    assert_eq!(st.recordings("home", &phone.key.id, 0, i64::MAX).unwrap().len(), 3);
    soon("the main one knows it has all", async || main.health().await.computers.iter().all(|c| c.behind == 0)).await;
    let both = main.health().await.computers;
    assert_eq!(both.iter().map(|c| (c.main, c.in_charge, c.online, c.behind)).collect::<Vec<_>>(), [(true, true, true, 0), (false, false, true, 0)]);
    soon("the main one knows the spare's certificate, for the cameras", async || {
        let rows = main.store().get_prefix("computer:").unwrap();
        rows.len() == 2 && rows.iter().all(|(_, c)| serde_json::from_str::<serde_json::Value>(c).unwrap()["certificate"].as_str().is_some_and(|h| h.len() == 64))
    })
    .await;
    soon("when the camera was last there", async || spare.store().cameras("home").unwrap()[0].seen > 0).await;
    // a browser that opens the spare's page is sent to the one in charge
    let (code, page) = spare.get("/watch?home_id=home").await;
    assert_eq!((code, page.contains(&format!("location: http://127.0.0.1:{}/watch?home_id=home", main.http))), (307, true), "{page}");
    assert_eq!(spare.get("/api/me").await.0, 421);
    assert_eq!(spare.get("/api/discover").await.0, 405, "phones may ask it which home it is");

    // --- the main one stops: the spare takes over
    main.stop();
    drop(camera);
    soon("the spare is in charge", async || spare.in_charge().await).await;
    let (mut camera, m) = phone.connect(&spare).await;
    assert!(matches!(m, Msg::Welcome { home_name, .. } if home_name == "Home"), "the phone needs no new approval");
    let third = phone.records(&mut camera, day + 120_000).await;
    let mut owner = spare.owner().await;
    owner.act(Action::DeleteRecording { home_id: "home".into(), camera: phone.key.id.clone(), recording: format!("p{day}") }).await.unwrap();
    owner.act(Action::SetCamera { camera: phone.key.id.clone(), name: "Front door".into(), settings: CameraSettings::default() }).await.unwrap();
    let both = spare.health().await.computers;
    assert_eq!(both.iter().map(|c| (c.main, c.in_charge, c.online)).collect::<Vec<_>>(), [(true, false, false), (false, true, true)]);
    assert!(owner.act(Action::Computer { home_id: "home".into(), computer: both[0].id.clone(), what: ComputerAct::Remove }).await.is_err(), "the main one can't be taken out");

    // --- the main one is back: it catches up, then takes over again
    main.start(None);
    soon("it is up", async || main.status().await.is_object()).await;
    assert!(!main.in_charge().await, "not before it has caught up");
    soon("the main one is in charge again", async || main.in_charge().await).await;
    assert!(main.store().has(&third).unwrap(), "with what it missed");
    soon("the spare steps back", async || !spare.in_charge().await).await;
    let t = tokio::time::timeout(Duration::from_secs(3), async { while !matches!(camera.0.next().await, None | Some(Err(_) | Ok(Message::Close(_)))) {} }).await;
    assert!(t.is_ok(), "and lets its cameras go");
    let st = main.store();
    assert!(!st.has(&first).unwrap(), "what the owner deleted meanwhile is gone here too");
    assert_eq!(st.cameras("home").unwrap().iter().map(|c: &Camera| c.name.as_str()).collect::<Vec<_>>(), ["Front door"]);
    let (mut camera, m) = phone.connect(&main).await;
    assert!(matches!(m, Msg::Welcome { .. }));

    // --- a short stop (an update) changes nothing
    main.stop();
    main.start(None);
    soon("back from a restart", async || main.in_charge().await).await;
    assert!(!spare.in_charge().await);
    drop(camera);

    // --- the owner makes the spare the main one
    let id = main.health().await.computers[1].id.clone();
    main.owner().await.act(Action::Computer { home_id: "home".into(), computer: id.clone(), what: ComputerAct::Main }).await.unwrap();
    soon("the other one is the main now", async || spare.in_charge().await && !main.in_charge().await).await;
    let back = spare.health().await.computers.into_iter().find(|c| !c.main).unwrap().id;
    spare.owner().await.act(Action::Computer { home_id: "home".into(), computer: back.clone(), what: ComputerAct::Main }).await.unwrap();
    soon("and back", async || main.in_charge().await && !spare.in_charge().await).await;
    (camera, _) = phone.connect(&main).await;

    // --- and takes it out: it keeps its videos, and nothing that opens the home
    main.owner().await.act(Action::Computer { home_id: "home".into(), computer: id, what: ComputerAct::Remove }).await.unwrap();
    soon("the spare is out", async || spare.store().get("out").unwrap().is_some() && spare.store().get("owner").unwrap().is_none()).await;
    let st = spare.store();
    assert_eq!((st.get("owner").unwrap(), st.get_prefix("computer:").unwrap()), (None, vec![]));
    assert!(st.has(&second).unwrap());
    tokio::time::sleep(TIMES.dead * 2).await;
    assert!(!spare.in_charge().await && main.in_charge().await);
    assert_eq!(main.health().await.computers, []);
    phone.records(&mut camera, day + 240_000).await;
}
