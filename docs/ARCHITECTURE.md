# homecam architecture

Agreed on 2026-12-09, in a question-by-question review. Every decision below was made explicitly, and the rejected options are noted where they matter. Phases and progress are tracked in [ROADMAP.md](ROADMAP.md).

## Requirements

- Any device with a camera, in a **browser** (later also a native app), can be a camera.
- Recordings are saved where the owner chooses: **inside the camera**, in a **folder** on the computer or the LAN (written by the camera itself or by the agent), and/or on **our paid server** (settled 2026-12-12, see The big picture and Where video is kept). We build all three.
- **Store and send as little video as possible, at the best quality possible.**
- Self-hosted first: the folder and the agent are free and run at home. The server is ours only, a paid service (2026-12-12, evening; before, it was installable by anyone and never hosted other people's video).

The kitchen numbers behind the design (2026-12-06 to 12-08):
- Continuous recording at 720p, 10 fps, 0.5 Mbit/s uses **5.4 GB/day**.
- Movement covers only **12–19 minutes a day**.
- About 99% of continuous video therefore shows an empty room.

## The big picture: folder, agent, server (settled 2026-12-12, evening)

Three levels. Each works on its own; the next one adds to it.

| Level | What you do | What you get | Cost |
|---|---|---|---|
| **1. Folder** | Open the app (our public site, installable) on a computer and pick where the camera saves: a folder on that computer, or a LAN share mapped as a drive. | Recording of periods with movement, and watching the recordings on any computer that opens the same folder. | Free |
| **2. Agent** | Install `homecamd-agent` on any always-on machine in the house (the same computer or another one), pointed at the folder. | A small server for the house: phones as cameras, live view, recaps written into the folder, video kept on cameras, one owner password. Outside access only if you open a port with your own domain (DIY). | Free, self-hosted |
| **3. Server** | Subscribe, self-service. Our server only: private, not installable by others. | Everything: outside access with our subdomain, notifications, an off-site copy of the video, many homes in one login, family accounts and sharing. | Paid |
| **3+. Hosted agent** | A higher plan, for homes without an agent. | The server does the agent's job: cameras send to it, and it keeps the video and makes the recaps. | Paid, higher |

**The folder is the contract.**
- Same layout as every store (see Storage): `<folder>/<site>/<camera>/YYYY/MM/DD/<piece file>`. Each file name carries the time, length, kind, period, seq and hash, so listing the folder is the history. Reading it needs no list file and no database. A `homecam.json` at the top holds the home's id and name (the first camera or the agent writes it; an agent refuses a folder of another home), and a `camera.json` in each camera's folder its name.
- **Writers:** a computer's browser camera writes the folder directly (File System Access API: Chrome and Edge on desktop). Phones, the Android app and Linux cameras send to the agent, which writes the same layout. Each camera writes only its own subfolder, so many cameras can share one folder.
- **Readers:** the viewer opens the folder (it asks once, or gets the folder from the agent) and plays the files. The agent indexes the folder. Its SQLite index (the pieces can be rebuilt from the files; it also holds the agent's own settings) goes on the agent's own disk with `INDEX_FILE` when the folder is a network share. Every 30 s the agent takes in what cameras wrote.
- **Cleanup without an agent:** each camera prunes its own subfolder by a days limit and a size cap. A browser can't see how much space a picked folder has left. With an agent, its disk floor applies.

**Without an agent:**
- No live view. The viewer shows recordings, a few seconds behind.
- No phone cameras. A phone can't write to a LAN folder: iPhone browsers can't pick folders at all, and Android at best picks a folder on the phone. A phone camera needs an agent or the server.
- No recaps, no notifications and no approval. Access to the folder is the permission: whoever can open it can watch and delete.
- The browser may ask for folder permission again after a restart, and the camera page must stay open.

**The paid server:**
- Accounts, self-service billing, and plans with a GB limit.
- When payment stops, the account is read-only for 30 days (watch and download), then deleted. Home folders are never touched.
- This reverses "we never host other people's video": the paid server keeps video for those who pay.
- Notifications are server-only: browser push needs a real certificate, which a LAN agent doesn't have.

## Roles

```
                 ┌──────────── remote server (any public Linux box, HTTPS) ────────────┐
                 │ serves the web app · home names (DNS) and certificates ·            │
                 │ relays outside viewing · full copy of every site · one owner · sites│
                 └──────▲───────────────────────────▲──────────────────────────────────┘
     discovery, invites │                           │ agent connects out; forwards everything
                        │                           │
   phone/PC browser ════╪═ HTTPS + WebSocket on the LAN ═► LAN agent (Linux) ◄── homecamd-camera
   (camera or viewer)   │  https://<id>.home.<domain>      store · serves the app on the LAN
   outbox when cut off ─┘  uploads + live view             owner password for changes
```

| Role | What it is | Runs on |
|---|---|---|
| **Camera** | Captures and detects movement. It **decides what leaves the device**, encodes once, and uploads to its agent. | Browser (v1); the Android app (records with the screen off; Rust core `crates/camcore`); homecamd on Linux (the kitchen, today's capture); later Linux and RTSP cameras on the new protocol |
| **Agent** | A small server for the house, free: keeps the site's recordings in its folder, serves LAN viewing, live view and recaps, and forwards to the server when there is one. It replaces the server on the critical paths with basic features. One per site, **optional** (2026-12-12, evening): a home can be computer cameras and a folder only. | Linux (static binary + systemd) |
| **Server** | Serves the web app over HTTPS, finds homes, answers DNS for the home names and gets their certificates, relays outside viewing, keeps a copy of every site that ticks Server, and holds the accounts. **Optional** (2026-12-12; it was required from 2026-12-11). **Ours only, paid** (2026-12-12, evening): not installable by others; see The big picture. | Our public machine |
| **Viewer** | History, periods, playback and live view. The same web app as the camera, in a different mode. | Any browser; the app can be installed to the home screen |

Agent and server are built from one Rust crate (`crates/homecamd`), as separate programs: `homecamd-agent` and `homecamd-server` (since 2026-12-12; before, one `homecamd` with roles).

A **site** is one home: one agent and its cameras. One server serves many sites, and every record carries a site id.

## Boundaries (settled 2026-12-12)

Five contexts. Each owns one job and its data; they talk **only through `proto`** (pieces and messages), except the recap worker, which shares the home's store files with the agent.

```
 CAPTURE                     HOME (1 per house)                 CLOUD (1 public server)
┌────────────────────┐      ┌───────────────────────┐         ┌──────────────────────────┐
│ browser camera     │      │ homecamd-agent        │         │ homecamd-server          │
│ Android app        │─────►│  store, approval,     │────────►│  owner account, homes,   │
│ homecamd-camera    │◄─────│  retention, health,   │◄────────│  copy of every home,     │
│ (Linux, RTSP later)│ live │  LAN app, live relay  │ outside │  outside viewing         │
│  all on camcore    │      ├───────────────────────┤ viewing └────────────▲─────────────┘
└────────────────────┘      │ homecamd-recaps       │                      │
                            │  same store files     │                      │
                            └───────────▲───────────┘                      │
                                        │ home Wi-Fi                       │ outside
                            ┌───────────┴──────────────────────────────────┴───┐
                            │ VIEWING: the web app, watch mode (installable)   │
                            └──────────────────────────────────────────────────┘
```

| Context | Owns | Programs and code | Talks to |
|---|---|---|---|
| **Capture** | What to keep: detection, encoding, pre-roll, periods, the outbox | `crates/camcore` (the one recording core: native, Android, browser), `crates/detect`, `crates/media`; the browser camera (`web/src/camera.rs`: frames, WebCodecs, OPFS), the Android app (`android/`), `homecamd-camera` (Linux: ffmpeg in, camcore inside) | its agent, through the camera link (key proof, have/want/ack, live, settings, power) |
| **Home** | The home's footage: store, which cameras may join, the disk floor, health, serving the app on the LAN, live relay | `homecamd-agent` (`crates/homecamd/src/home/`), `crates/store` | cameras, viewers on the LAN, its server |
| **Recaps** | The day's picture and video | `homecamd-recaps` (`crates/homecamd/src/recaps/`): its own process on the home machine, low priority; reads the agent's store files and adds recap pieces there | the store files only |
| **Cloud** | Reaching homes from outside and keeping the copy away from home: owner account, sites, forwarding | `homecamd-server` (`crates/homecamd/src/cloud/`), `crates/store` | agents, viewers outside |
| **Viewing** | Watching, and the owner's actions | the web app's watch mode (`web/src/watch.rs`, `player.rs`) | an agent (home Wi-Fi) or the server (outside) |
| **Contract** | The shared language | `crates/proto` | everyone |

Rules:
- **One recording core.** Every camera records through `camcore`; a device only supplies frames, an encoder and storage. A fix lands once for all cameras.
- **Two ways in for cameras** (2026-12-12, evening; before, only the agent): a computer's browser camera may write the home folder directly, with no agent. Every other camera connects to its agent, gets approved and shows in Health. The Linux camera never writes into a store.
- **One program per role:** `homecamd-agent`, `homecamd-server`, `homecamd-camera`, `homecamd-recaps` (`crates/homecamd/src/bin/`), each with its own folder: `home/`, `cloud/`, `camera/`, `recaps/`; shared code in `common/` (TLS, login, piece exchange, live fan-out, disk floor, and `marks`: what the home's programs leave each other in the store, such as approvals and which recap days to rebuild). A role's program never uses another role's folder.
- **Recaps never slow recording:** a separate process, low priority, capped threads; if it crashes, the agent goes on.
- Tools belong to a role: `homecamd-agent password`, `homecamd-server add-site`, `homecamd-recaps add` (old days), `homecamd-camera replay` (old recordings through the detector).
- Gone: `motionbox` (the Alfred-era file tool); its scoring of detection against the checked kitchen footage moves to `eval/`.

## What a camera records

- **Periods at full quality.**
  - When the detector opens a period, the camera sends what it buffered just before (pre-roll, default 10 s), then everything until the period ends, plus post-roll (default 5 s).
  - The pre-roll covers the detector's ~1.5 s delay. It is kept in RAM, about 5 MB at 4 Mbit/s.
- **Between periods:** a setting per camera.
  - Default: **one picture a minute**, about 0.07 GB/day.
  - Options: nothing, or low-resolution continuous video (e.g. 360p 2 fps, about 0.2–0.5 GB/day).
- **Each period has one picture:** the peak moment, stored clean. The movement boxes are kept as data, and the viewer draws them on top.
- **Quality:** a setting per camera. Default: the camera's resolution capped at **1080p, 15 fps**, encoded at constant quality, not constant bitrate.
- **Codec:** the most efficient codec the camera can encode **that every viewer of the site can decode**. After the proofs:
  - H.264 at a target bitrate by default: 720p 2.5 Mbit/s, 1080p 4 Mbit/s. Chrome's H.264 has no constant-quality mode.
  - VP9 or AV1 at constant quality where the camera can afford it.
  - Viewers report what they can decode, and the site keeps that list.
  - In practice: H.264 today, HEVC or AV1 where the whole site supports it.
  - A new viewer that lacks a codec gets a warning, and nothing breaks.
- **Audio:** a setting per camera, **off by default**. When on: Opus at 24–32 kbit/s, inside periods only.
- **Encode once.** Stores never re-encode or transcode. They keep and forward the bytes.
- **Formats:**
  - fragmented MP4 (CMAF) for video, which plays in every browser through Media Source Extensions;
  - JPEG for pictures.
- **Expected volume per camera:** about 0.5–0.9 GB/day with the defaults, against 5.4 GB/day today. Each recorded second has about 8× today's bitrate.

### In the browser

| Step | How |
|---|---|
| Frames | `new VideoFrame(video)` on `requestVideoFrameCallback` (works in Chrome, Safari and Firefox) |
| Frames for detection | Draw the video to a 320×184 canvas twice a second; `crates/detect` compiled to WebAssembly (40 KB) |
| Encoding | WebCodecs `VideoEncoder`, a keyframe every 2 s. It runs all the time, because the pre-roll is encoded video. |
| MP4 writing | Rust compiled to WebAssembly, shared with the native side |
| Outbox | Origin Private File System, with `navigator.storage.persist()` requested so the browser doesn't evict it |
| Keeping the camera on | Screen Wake Lock; phones are documented as "plugged in, screen on". Phone browsers stop the camera when the screen locks. Screen off needs the Android app (iPhones cannot at all). |
| Battery and heat | Battery Status API (Chrome on Android) and Compute Pressure API where present; on battery or hot the camera drops to 720p, 10 fps and reports `Power` to the agent for Health. |

### Linux cameras (`homecamd-camera`, 2026-12-12)

- ffmpeg reads the webcam and gives two streams: H.264 at the size and rate the recording asks for (the Intel GPU's encoder when it works, else x264; a keyframe every 2 s), and a JPEG twice a second, which is both the detector's frame and the picture the recording asks for.
- `camcore` does the rest, as on phones: periods with pre-roll, the outbox on disk, the link to the agent. No camera writes into a store directly any more.
- The kitchen still runs its old program (its own capture, writing straight into the store on the same laptop), pinned, until the owner switches it.

## Moving the bytes

### Camera to agent: straight to the agent on the LAN

Revised 2026-12-11 (was: WebRTC introduced by the server). Goal: the home network needs no internet and no setup on any device.

Browsers allow the camera (and the WebCrypto we use for camera keys) only on HTTPS pages. So the agent has a **real certificate for its own name**, and serves the whole app itself:

1. Each home gets a random name under the server's domain, e.g. `k7f3.home.example.com`. Random, because every certificate is public (Certificate Transparency logs): the name says nothing about the home.
2. **The server answers DNS** for `home.example.com` (one NS record at the domain registrar, once). The name points to the agent's address **on the home network**. The agent reports its address whenever it changes.
3. The agent gets a Let's Encrypt certificate for its name. Its key stays on the agent; the server only answers the DNS challenge. Renewed every ~60 days, needing the internet then.
4. Devices open `https://k7f3.home.example.com`: a real certificate, no warning, nothing to install. The agent's plain address (`http://192.168.x.x:8766`) forwards there.
5. Cameras and viewers talk to the agent over a **WebSocket on that page**. No server introduction, no WebRTC.

What this means:
- **Video never crosses the internet** on its way to the agent.
- **Internet down:** names are cached for a day (DNS TTL), so most outages go unnoticed; open connections keep going; watching always works on the plain address. Only starting a camera on a device that never looked the name up waits for the internet.
- **A router that blocks the name** (DNS rebinding protection: public names pointing to home addresses) breaks the direct path. The viewer detects this and shows the one router setting to change. There is no fallback path (decided: one way only).
- **Cameras talk only to their agent.** If the agent is unreachable, recordings wait in the camera's **outbox**. When the outbox is full, it drops the oldest between-period items first, then the oldest periods. Default outbox limit: 2 GB. The viewer shows "agent offline since…".

### Agent to server

- The agent keeps an **outgoing** connection to the server (WebSocket over HTTPS). No router ports are opened.
- It forwards **everything**: periods, pictures and between-period items, as soon as they are stored.
- The same connection carries outside viewing: the server asks the agent for history or a live stream, and the agent answers through it.

### The sync unit: pieces

Everything that moves is a **piece**:
- a 2-second chunk of a period clip;
- a picture;
- a between-period item;
- an index record.

Each piece:
- is named by its SHA-256 (available in WebCrypto and in Rust);
- carries site, camera, UTC time range and period id.

The exchange is the same on every hop: *"I have pieces X, Y, Z. Which do you lack?"*, then send, then acknowledge.
- **Idempotent:** sending the same piece twice is harmless.
- **Resumable** after any interruption.
- The sender drops its copy (outbox) only after the receiver acknowledges.

Period clips are sent while they are still being recorded, chunk by chunk. A stolen or broken camera has already delivered most of the event.

## Storage

- **Layout per store:**
  - files under `<root>/<site>/<camera>/YYYY/MM/DD/`, named in **UTC**;
  - a SQLite index (periods, pieces, between-period items) that can be rebuilt by rescanning the files.
- **Time:** stored in UTC. Each site has a time zone, and the viewer shows local time.
- **Retention:** keep **until the disk is nearly full**.
  - Always leave the larger of **10% of the disk and 20 GB** free.
  - Delete oldest first: video first, period pictures and the index last.
  - Each store applies this on its own, so the server may hold older video than the agent, or the reverse.
- **Deletes reach everywhere** (2026-12-12; before, deletes were local): an owner deleting a period removes it from the cameras, the agent and the server. The disk floor and days limits stay local: each place applies its own. Each place remembers a delete for 7 days (kv `deleted:<site>/<camera>/<period>`) and passes it on again on each reconnect (`Forget`), so one that was offline catches up; pieces of a deleted period that arrive late are acknowledged and dropped.

## Where video is kept (settled 2026-12-12)

A setting per home, which a camera can override (e.g. a bedroom camera that never leaves the house): tick where **full video** is kept, at least one.

| Place | What it is | Limit |
|---|---|---|
| **Camera** | Inside the device: the Android app and `homecamd-camera` on disk, browser cameras in browser storage (OPFS). | The disk floor, plus a cap the owner sets (default 8 GB on phones); browsers get what the browser grants. Oldest first. |
| **Home** | The home folder on the LAN: written by the agent, or directly by a computer's browser camera. | The disk floor with an agent; without one, each camera's size cap. |
| **Server** | The remote server's copy. | The disk floor. |

- **Default:** Home, plus Server when the home has one. Cameras keep only their outbox, as before.
- Every place can also have a **days limit** (e.g. Home 30 days, Server 7).
- **The list, pictures and stills always go to every store** the home has (agent and/or server), whatever is ticked: the history stays browsable everywhere.
- **Video kept on a camera is fetched on demand.** The store lists the period and its picture; when someone watches, it asks the camera for the clip and streams it through, **keeping nothing**. A camera that is off shows "on the camera, offline"; a lost or broken camera loses its video. Browser cameras can serve it only while their page is open.
  - How: the agent tells each camera on connect whether to keep its clips (`Hold`, with the cap and days). A camera that keeps them moves each acknowledged clip to `kept/` beside its outbox (native) or in OPFS (browser) instead of deleting it. When the video is kept on the camera only, the agent lists the clip without its bytes (`Piece.held`, an entry with an empty path) and passes the entry on to the server. A viewer's fetch of a held clip becomes a `Want` to the camera (through the agent, from the server); its frames go straight back to whoever asked.
- ~~A home needs one always-on store~~ (reversed 2026-12-12, evening): a home can be computer cameras and a folder only. Phone cameras still need an agent or the server.
- **The server is optional.** Without one:
  - On the LAN the agent serves `https://<lan ip>` with a self-signed certificate (each phone accepts a warning once: browsers allow cameras only on secure pages); watching also works on plain `http://<lan ip>`. The Android app and Linux cameras use plain `http://` either way.
  - From outside: the agent can **open a port** (forwarded on the router). With the owner's own domain (DIY), the agent gets its own Let's Encrypt certificate. Our subdomain for it is a paid-server feature (2026-12-12, evening; before, free).
  - Or LAN only.

## Access

| Where | Who | What |
|---|---|---|
| LAN | anyone on the home network | watch live and history; turn a device into a camera |
| LAN | owner (password) | delete, change settings, remove cameras |
| Folder (no agent) | whoever can open the folder | watch and delete; there is no password |
| Outside | owner account only (password + optional 2FA code) | everything, through the server |

- **What counts as LAN:** the agent accepts a no-login session only when the connection actually arrives from its own subnet.
- **Owner password:** checked by the server. The agent keeps a synced verifier (an Argon2 hash), so owner changes on the LAN also work during an internet outage.
- **Finding the agent:**
  - By default, the server offers a LAN phone the sites whose agent shares its public IP: the same IPv4 address, or the same IPv6 /56 prefix. The page and the agent learn both of their addresses from the server's IPv4-only and IPv6-only hostnames.
  - Per site, the owner can switch to **link or QR only**, so the site name is never offered by IP.
  - **Invites:** the owner makes a QR or link in the viewer. It names the home (its `https://<id>.home.<domain>` address); the device must still be on the home Wi-Fi to record. An invite works for **7 days, for any number of devices**, and the owner can delete it sooner.
  - With carrier NAT, strangers may see an offered site name, but the subnet check stops them from connecting.
- **Device identity:**
  - A camera creates a non-extractable key in WebCrypto on first use.
  - The agent records that key when the camera first connects from the LAN, and asks it to sign a challenge on every connection.
  - **Every new camera waits for the owner's approval**, invite or not (decided 2026-12-11).
  - The owner can remove a camera.
- **Grouping:** a home is one agent and its cameras; inside a home, cameras are one list by name. No rooms or tags (decided 2026-12-11).
- **The server is trusted.** It sees plain video (TLS in transit; encrypting its disk is up to whoever runs it). Encrypting video so the server cannot read it was considered and **rejected for now**.

## Viewing

- **Web app only.** Written in Rust with **Leptos, rendered in the browser only.** Agent and server serve the same static files plus an API.
- **Live view, on demand** (revised by the proofs, see PROOFS.md):
  - Nothing streams while nobody watches.
  - When someone watches, the camera forwards **its recording stream**, frame by frame, as fragmented MP4. Viewers play it with Media Source Extensions (`ManagedMediaSource` on iOS).
  - The path: camera to agent over its WebSocket, then to LAN viewers over theirs, or through the server to outside viewers.
  - No second encoder and no media relay are needed. Not yet adaptive to bandwidth.
- **History:** sites, cameras, days, periods (picture with boxes drawn), between-period pictures and playback.
  - Playback streams from the agent on the LAN, and from the server outside.

## Day recaps

Settled with the owner on 2026-12-10. A recap is, per camera and finished day (in the home's timezone), a picture of up to 9 moments and a 10 s video, with the picture as the video's cover.

- **Who builds:** the home machine, alone, in its own process (`homecamd-recaps`, next to the agent; decided 2026-12-12). It has the footage, and recaps keep coming through internet outages. The server never builds; it stores and serves the recaps it receives, like any piece.
  - Recaps are the one exception to "encode once": a store makes new files from its pieces. It never changes the pieces themselves.
- **When:** finished days only. Today gets its recap after midnight.
- **Which days:** every day that has footage and no recap, newest first. This covers the agent being off for a while, and the first run on a store that already has days in it. Recaps stop at the oldest footage on the agent.
- **Rebuilds:** only when footage for that day is added (a camera's outbox delivering late) or the owner deletes something from that day. The agent marks the day; the next pass rebuilds it. A rebuild has a higher `seq` and replaces the older recap in every store.
  - **The disk floor never causes a rebuild.** When old footage goes, the day's recap stays as built.
- **Cost on the agent:** one build at a time, at low priority, with ffmpeg's threads capped. About 5 s and 160 MB per camera-day (measured on the kitchen's 1080p footage).
- **Keeping:** pictures for good; videos 90 days. Both are pieces (`recap`, `recap_video`), forwarded to the server.
- **Reaching you:** in the viewer only, at the top of each day. No push or email, and no combined home recap (decided 2026-12-11).
- **Days from before the store:** a one-time `homecamd` command adds recaps built from old recordings to a store. For the kitchen, Dec 1–9 are added when the kitchen switches to the new agent: the pinned old program still has `replay --store` (old recordings into a scratch store) and `recap`; `recap-add` then adds each day.

## Failure modes

| What fails | What happens |
|---|---|
| Agent down (off, crashed, stolen) | Cameras keep recording into their outboxes and deliver when it returns. The server already has everything forwarded before the failure. |
| Internet down | The LAN works on its own: the home name is cached, open connections keep going, watching works on the plain address. Outside viewing waits. The agent queues for the server. |
| Router blocks the home name | The direct path fails; the viewer says which router setting to change. |
| Server down | Same as internet down for new connections. The agent queues its forwarding. |
| Camera tab closed or screen locked | A browser camera stops; the viewer shows it as offline (a phone browser cannot record in the background). The Android app keeps recording. |
| Recap worker crashes or hangs | Recording and the agent are unaffected; the next run builds what is missing. |
| Disk at the floor | That store deletes its oldest video. Other stores are unaffected. |
| Browser evicts storage | Avoided by requesting persistent storage. If it happens anyway, the outbox contents are lost. |

## Code

```
crates/proto      the contract: pieces and messages        native + wasm
crates/detect     detector and period grouping             native + wasm
crates/media      fMP4 writer/reader                       native + wasm
crates/camcore    the recording core of every camera       native + Android + wasm
crates/store      time, pieces, index, retention           native
crates/homecamd   one program per role: agent, server, camera, recaps
android/          the Android camera app (Kotlin + camcore)
web/              Leptos app (camera mode + viewer)        wasm
```

Libraries:
- `rustls` with `instant-acme` (server and home certificates);
- a small authoritative DNS answerer in the server for the home names;
- `str0m` (WebRTC peer, proven in phase 3): goes with the direct LAN path.
- `rusqlite` (index);
- `leptos` 0.8 in browser-only mode (proven: 82 KB brotli for a small app).

## Proofs before building

Done in phase 3; the results and what remains untested are in [PROOFS.md](PROOFS.md). The four risks were:

1. **The upload path:**
   - a Rust WebRTC peer on the agent takes steady uploads from Chrome, Firefox and iPhone Safari over the LAN;
   - the subnet check works even though browsers hide their own local address behind mDNS names.
2. **Encoding in the browser:**
   - WebCodecs encoding at 1080p 15 fps on a phone;
   - the pre-roll buffer, the wasm detector and the outbox with persistent storage;
   - heat and battery on a plugged-in phone.
3. **Leptos download size** and first load on a phone over a slow network.
4. **Site discovery** when the phone arrives over IPv6 and the agent over IPv4, and under carrier NAT.

## Not in v1

- alerts (planned: Web Push with the period picture)
- native apps
- Windows and macOS agents
- Linux and RTSP cameras on the new protocol
- encrypting video so the server cannot read it
- re-encoding old video to save disk
- smarter grouping (merging visits, labels)
