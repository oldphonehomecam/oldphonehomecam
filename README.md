# homecam

Periods with movement, live view, day recaps and history for our cameras. It replaced Alfred in the kitchen on 2026-12-12; outside viewing comes back with the public server.

**Setting up a home with an AI coding agent:** [AGENTS.md](AGENTS.md), "Setting up a home". By hand: `./install.sh` (`--help` for the options).

The base everything is built on (principles, parts, limits, how it works) is [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md); the backlog is in [docs/ROADMAP.md](docs/ROADMAP.md).

- **Kitchen cam** = this laptop (HP webcam): `homecamd-camera` sending to `homecamd-agent`, both on this laptop.
- **Living room cam** = a Windows PC on the LAN. Not set up yet: it joins as a browser camera once the agent serves HTTPS.

## How the kitchen runs (since 2026-12-12)

```
/dev/video0 ─ ffmpeg (VAAPI H.264, 2 JPEG/s) ─ homecamd-camera ─► homecamd-agent ─► ~/Videos/homecam/store
                                                                    ├─► http://home-computer:8766/watch
                                                                    └── homecamd-recaps (day recaps)
```

| unit | runs | what |
|---|---|---|
| `homecam-camera.service` | `bin/homecamd camera` | the webcam: periods with pre-roll at 720p, a still a minute, live view on demand |
| `homecam-agent.service` | `bin/homecamd agent` | the store, the viewer on the LAN, approvals, the disk floor |
| `homecam-recaps.service` | `bin/homecamd recaps` | day recaps, at low priority |

`bin/homecamd <role>` reads `homecam.env` and runs `target/release/homecamd-<role>` (build with `cargo build --release -p homecamd`, and `web/build.sh` for the app). Logs: `journalctl --user -u homecam-camera -u homecam-agent -f`. The camera costs about 10% of a core and 280 MB (mostly ffmpeg). History from before the switch is the camera "Kitchen (before Dec 12)" (id `kitchen`); the new one is "Kitchen".

**Stop recording on this laptop:** `systemctl --user stop homecam-camera` (the agent and its videos stay). It starts again at the next login unless you also run `systemctl --user disable homecam-camera`. To record again: `systemctl --user start homecam-camera` (`enable` to start at login). The bar shows it (`homecam-tray.service`): a red dot while the webcam records, a grey ring while only the agent runs; its menu stops and starts the webcam, and a notification with "Stop camera" comes when it starts. Also `bin/homecamd camera stop|start|status`.

### The old stack (until 2027-01-11)

Until 2026-12-12 one ffmpeg recorded 24/7 and fed Alfred's virtual camera (v4l2loopback), and a pinned older `homecamd` found the periods. The recorder, its remux timer and the loopback setup are gone (the module stays loaded until a reboot, or `sudo modprobe -r v4l2loopback`; its boot files are `/etc/modprobe.d/v4l2loopback.conf` and `/etc/modules-load.d/v4l2loopback.conf`). Its 24/7 recordings (56 GB in `~/Videos/homecam/kitchen`) age out with `homecam-prune` (30 days) and stay viewable at http://127.0.0.1:8765 (`homecam-viewer`). After that, `bin/homecam-prune`, `bin/homecam-viewer`, `viewer/`, their units, the old-stack lines in `homecam.env` and the pinned program (`~/.local/share/homecam/kitchen-homecamd`, kept for a rollback) go. The index as it was before the switch: `~/Videos/homecam/index-backup-2026-12-12.sqlite`.

How the detector stays cheap: the camera decodes 2 frames per second at a small size; the detector (`crates/detect`) compares structure rather than brightness, so lamps, sun and auto-exposure do not count as movement, and it needs movement in bursts (3 moving frames, each within 3 s of the previous one).

### The piece store

The store (docs/ARCHITECTURE.md) is `~/Videos/homecam/store/home/<camera>/YYYY/MM/DD/`, in UTC:
- per period: a record (JSON), its picture, and its clip from 10 s before to 5 s after, as an init segment plus 2-second fragments;
- between periods: one still a minute.

It keeps everything until free space falls below the larger of 10% of the disk and 20 GB, then deletes the oldest video first. `index.sqlite` can be rebuilt from the file names. Inspect it with `sqlite3 ~/Videos/homecam/store/index.sqlite "select kind, count(*) from pieces group by kind"`.

### Agent and server

`homecamd-agent` serves this store to the home: browser cameras and viewers on the LAN use its own page (Health shows its address). If the home has a server, it links out to it, forwards the lists and pictures plus the video the home keeps there, and relays live video and settings changes for the owner outside. `homecamd-server` is optional: the public side with the web app, signaling, discovery by public address, the owner's login (password plus optional TOTP), and a copy of each home. Where video is kept (cameras, home, server) and for how long is the owner's choice in the viewer's "Video kept" panel; an owner's delete reaches every place. Setup: docs/SERVER.md.

On this laptop the agent runs (`homecam-agent.service`) without a server yet: it serves the LAN only, including the web app's viewer over plain HTTP at **http://home-computer:8766/watch** (cameras, the day's periods with pictures, playback, live view; changes need the owner password). With a server, put `SERVER_URL` and `AGENT_TOKEN` in `~/.config/homecam/agent.env` and restart the unit.

Without a server, `bin/homecamd agent password` (reads it from stdin) makes an owner on the agent and `bin/homecamd agent name "<name>"` names the home (install.sh does both), and `AGENT_HTTPS=0.0.0.0:8767` serves the whole app over HTTPS with a self-signed certificate (browsers warn once), so phones on the LAN can be cameras. Once a home has an owner, a new camera waits on the watch page until the owner approves it.

Day recaps: after midnight `homecamd-recaps` (its own low-priority process next to the agent, sharing its store; `systemd/homecam-recaps.service`) makes, for each camera, a picture of the day's moments and a 10 s video, shown at the top of each day in the viewer (docs/ROADMAP.md). `homecamd-recaps build <store> <site> <camera> <YYYY-MM-DD> <time zone> <out dir>` builds one into a folder to look at; `homecamd-recaps once <store> <site> <time zone>` runs a pass now; `homecamd-recaps add <store> <site> <camera> <YYYY-MM-DD> <time zone> <dir>` adds a recap built elsewhere for a day from before the store.

Health: under each home in the viewer, how the agent, the server link, the disks and each camera are doing. Any finished period can be saved as one MP4, and a day's recap saved or shared.

On a phone: the app can be added to the home screen. A phone camera must stay plugged in with the page open and the screen on (phone browsers stop the camera when the screen turns off); on battery it records at 720p, 10 fps, and its battery shows in Health.

Android phones can instead run the app in `android/` (see android/README.md), which keeps recording with the screen off.

### The web app (`web/`)

One Leptos (Rust to wasm) app for both modes, about 330 KB compressed:
- **Camera** (`/camera`): any browser with a camera records the same way the kitchen does. Its own detector in wasm, WebCodecs encoding (H.264; VP9 or AV1 when every viewer plays it and the hardware encodes it), periods with pre-roll in a persistent outbox (OPFS), upload to the agent with resume after any outage, live view on demand. Browsers allow cameras only on HTTPS pages, so camera mode is served by the server. Not yet: audio, and the "video between periods" setting.
- **Watch** (`/watch`): on the LAN from the agent's own page, outside through the server after login.
- Build: `web/build.sh` (rustup stable with the wasm32 target, `wasm-bindgen` 0.2.130 and `wasm-opt`), output in `web/dist`, which the agent and server serve. It is a separate crate (`web/`, out of the workspace) because it needs the wasm target and `web_sys_unstable_apis`.

### Linux cameras: `homecamd-camera`

A webcam on any Linux machine as a camera like the phones: the same recording core (`crates/camcore`), the same link to the agent (approval, Health, live view). ffmpeg reads the camera and encodes (the Intel GPU's encoder when it works, else x264); `crates/homecamd/src/camera/`.
- Run: `AGENT_URL=http://<agent>:8766 CAM_NAME=Kitchen INPUT_DEV=/dev/video0 SIZE=1920x1080 homecamd-camera`. The key and the outbox live in `~/.local/share/homecam/camera` (`CAMERA_DIR`). `homecamd-camera id` prints the id to approve.
- `homecamd-camera replay [--from DATE] [--to DATE] <recordings> <out>`: recorded files through the same recording, as if the camera saw them; writes the periods to `<out>/periods.csv` (used by `eval/`).

## Development

Rust workspace:
- `crates/detect`: the detector and period grouping, no I/O.
- `crates/proto`: the wire format (pieces, period records, messages, binary framing), native and wasm.
- `crates/media`: fragmented MP4: writes WebCodecs output, splits ffmpeg clips into pieces (`cargo run -p media --example fragments FILE` lists a file's fragments).
- `crates/store`: time and the CSV period index; with the `db` feature, the piece store (SQLite index plus files, disk floor, rebuild from file names).
- `crates/camcore`: the recording core of every camera (browser, Android, Linux); the exchange with the agent every camera follows (`uplink.rs`); natively also the outbox on disk, the camera's key and the link to the agent.
- `crates/homecamd`: one program per role (`src/bin/`), each with its folder: `home/` (`homecamd-agent`: its state in `agent.rs`, its LAN page and browser sessions in `lan.rs`, the server link in `link.rs`), `cloud/` (`homecamd-server`), `recaps/` (`homecamd-recaps`), `camera/` (`homecamd-camera`); shared in `common/`: `acme.rs` (certificates, TLS), `auth.rs` (passwords, TOTP, address proofs), `sync.rs` (piece exchange, queries), `live.rs` (live fan-out), `floor.rs` (disk floor), `marks.rs` (approvals, recap days), `cli.rs`.
- `web/`: the browser app (camera, viewer), see above.
- `eval/`: detection scoring (`score`).

- `./check.sh`: what every change passes: rustfmt (`rustfmt.toml`), strict clippy with warnings as errors (pedantic and nursery, set in `Cargo.toml` and `web/Cargo.toml`), and the tests.
- `cargo test`: synthetic scenes (lamp on/off, sunset, uneven lamp, exposure pumping, blinking, night, things walking, things left behind, burned-in clock) and date parsing. Runs in about 1 s.
- `eval/run.sh`: runs real kitchen footage through the cameras' recording (`homecamd-camera replay`) and scores against `eval/gold-kitchen.csv` (visits and sunlight windows checked by eye), plus nine generated light-change clips. Takes a few minutes; fails if results drop below the baseline (27/29 visits, 0 false alarms).

## Install (one time)

On an always-on Linux computer at home, from this folder (anywhere): `./install.sh`. It checks the tools (and says how to get any that are missing), asks the home's name, where to keep the video, whether to use this computer's webcam (off by default) and the owner password, builds the programs and the web app (a few minutes), runs the agent and the recaps as systemd user services (`--no-service`: you run `bin/homecamd agent`), and prints the address to open on a phone or laptop at home. The settings go to `~/.config/homecam/homecam.env` (this checkout's `homecam.env` is the kitchen's, used only when that file is missing). Run it again to update: it rebuilds and restarts, and asks nothing.

## Living room cam (Windows PC): what's needed

On 2026-12-01 no LAN host had SSH/RDP/SMB/WinRM reachable. To let Claude set it up remotely, run this once on the Windows PC in **PowerShell as Administrator**:

```powershell
Add-WindowsCapability -Online -Name OpenSSH.Server~~~~0.0.1.0
Set-Service sshd -StartupType Automatic; Start-Service sshd
# authorize this laptop's key (for an admin account Windows reads this file):
Add-Content -Path "$env:ProgramData\ssh\administrators_authorized_keys" -Value "<paste ~/.ssh/id_ed25519.pub from the laptop>"
icacls "$env:ProgramData\ssh\administrators_authorized_keys" /inheritance:r /grant "Administrators:F" /grant "SYSTEM:F"
New-NetFirewallRule -Name sshd-lan -DisplayName "OpenSSH (LAN)" -Protocol TCP -LocalPort 22 -Action Allow -RemoteAddress LocalSubnet
ipconfig | findstr IPv4   # tell Claude this address and the Windows user name
```

Planned setup there, the same idea as the kitchen:
- **OBS Studio** owns the webcam and starts **OBS Virtual Camera**. Alfred (Chrome) uses the virtual camera. OBS records with *Automatic file splitting* every 10 min, launched at logon with `--startvirtualcam --startrecording --minimizetotray`.
- This laptop pulls finished segments over SSH (`rsync`/`scp` timer) into `~/Videos/homecam/livingroom`. Motion is indexed here, and the viewer gets a camera switcher. Retention and history stay in one place.
