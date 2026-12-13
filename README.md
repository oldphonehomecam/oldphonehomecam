# homecam

Local 24/7 recording, periods with movement and history for our cameras. It is being built to replace Alfred; until live view and alerts exist, the kitchen still feeds Alfred through a virtual camera.

Where this is going: the design in [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) (three levels: a folder the browser camera writes, a free agent at home, and our paid server; full-quality periods only) and the phases in [docs/ROADMAP.md](docs/ROADMAP.md).

- **Kitchen cam** = this laptop (HP webcam). Built and tested here.
- **Living room cam** = a Windows PC on the LAN. Not set up yet; it needs remote access (see below).

## How the kitchen cam works

```
/dev/video0 (webcam) ─ ffmpeg ─┬─► /dev/video10 "Kitchen Cam" (v4l2loopback) ─► Chrome / Alfred
                               ├─► ~/Videos/homecam/kitchen/YYYY-MM-DD_HH-MM-SS.mp4  (10-min, 720p@10fps, ~500 kbps, timestamp burned in)
                               └─► ~/Videos/homecam/kitchen/motion-<epoch>.log        (scene-change score)
```

| piece | what it does |
|---|---|
| `bin/homecam-record` | one ffmpeg owns the webcam and fans it out (VAAPI on the Intel iGPU, libx264 fallback) |
| `bin/homecam-finalize` | every 2 min: remux closed `*.live.mp4` (crash-safe fragmented) into seekable `*.mp4` |
| `bin/homecam-prune` | hourly: delete > 30 days, and delete the oldest if /home drops below 40 GB free |
| `bin/homecam-viewer` | history page at http://127.0.0.1:8765: day picker, 24h timeline, motion events, player |
| `bin/homecamd` | runs the kitchen's pinned program (below): starts the recorder and finds periods with movement live |
| `homecam.env` | all settings (paths, bitrate, motion threshold, retention) |

## Periods with movement: the kitchen's program (pinned)

The kitchen runs an older `homecamd` (copied on 2026-12-12 to `~/.local/share/homecam/kitchen-homecamd`; `bin/homecamd` runs that copy), so building the code does not change it. It stays until the kitchen switches to `homecamd-camera` (below). It runs the recorder and finds periods with movement **as they happen**. It writes one picture per period to `~/Videos/homecam/kitchen-events/YYYY-MM-DD/` a few seconds after the movement stops (after the 15 s gap).
- Files are named by the period, e.g. `13-19-45_to_13-20-00_16s.jpg`. The picture is the full-resolution moment with the most movement, with red boxes.
- Each day also has an `index.csv` with start, end, seconds, kind (`motion`, `large` or `light`), and the segment and second to open.

How it stays cheap:
- The recorder also writes the camera's own MJPEG frames to homecamd (`HOMECAM_TAP=1`, a stream copy).
- homecamd takes 2 frames per second and decodes them at 1/4 scale in-process. There is no second pass over the video files.
- The detector (`crates/detect`) compares structure rather than brightness, so lamps, sun and auto-exposure do not count as movement. It needs movement in bursts (3 moving frames, each within 3 s of the previous one), so scattered flicker does not count either.

Operation:
- Runs as `homecam-recorder.service` (`bin/homecamd`, which starts `bin/homecam-record`). Logs: `journalctl --user -u homecam-recorder -f`; one line per period, plus hourly frame counts.
- Event folders follow the same `RETENTION_DAYS` as the video (`homecam-prune`).

### The piece store

homecamd also writes the new format (docs/ARCHITECTURE.md) to `~/Videos/homecam/store/home/kitchen/YYYY/MM/DD/`, in UTC:
- per period: a record (JSON), its picture, and its clip from 10 s before to 5 s after, as an init segment plus 2-second fragments, cut from the recording without re-encoding;
- between periods: one still a minute.

It keeps everything until free space falls below the larger of 10% of the disk and 20 GB, then deletes the oldest video first. `index.sqlite` can be rebuilt from the file names. Inspect it with `sqlite3 ~/Videos/homecam/store/index.sqlite "select kind, count(*) from pieces group by kind"`.

### Agent and server

`homecamd-agent` serves this store to the home: browser cameras and viewers on the LAN reach it over WebRTC, introduced by the server. If the home has a server, it links out to it, forwards the lists and pictures plus the video the home keeps there, and relays live video and settings changes for the owner outside. `homecamd-server` is optional: the public side with the web app, signaling, discovery by public address, the owner's login (password plus optional TOTP), and a copy of each home. Where video is kept (cameras, home, server) and for how long is the owner's choice in the viewer's "Video kept" panel; an owner's delete reaches every place. Setup: docs/SERVER.md.

On this laptop the agent runs (`homecam-agent.service`) without a server yet: it serves the LAN only, including the web app's viewer over plain HTTP at **http://home-computer:8766/watch** (cameras, the day's periods with pictures, playback, live view; changes need the owner password). The agent is the pinned program too; its live view of the kitchen follows the recorder's newest segment, about 2 s behind. With a server, put `SERVER_URL` and `AGENT_TOKEN` in `~/.config/homecam/agent.env` and restart the unit.

Without a server, `echo '<password>' | STORE_DIR=… homecamd-agent password` makes an owner on the agent, and `AGENT_HTTPS=0.0.0.0:8767` serves the whole app over HTTPS with a self-signed certificate (browsers warn once), so phones on the LAN can be cameras. Once a home has an owner, a new camera waits on the watch page until the owner approves it.

Day recaps: after midnight `homecamd-recaps` (its own low-priority process next to the agent, sharing its store; `systemd/homecam-recaps.service`) makes, for each camera, a picture of the day's moments and a 10 s video, shown at the top of each day in the viewer (docs/ROADMAP.md). `homecamd-recaps build <store> <site> <camera> <YYYY-MM-DD> <time zone> <out dir>` builds one into a folder to look at; `homecamd-recaps once <store> <site> <time zone>` runs a pass now; `homecamd-recaps add <store> <site> <camera> <YYYY-MM-DD> <time zone> <dir>` adds a recap built elsewhere for a day from before the store. (The kitchen's pinned agent still builds its recaps itself.)

Health: under each home in the viewer, how the agent, the server link, the disks and each camera are doing. Any finished period can be saved as one MP4, and a day's recap saved or shared.

On a phone: the app can be added to the home screen. A phone camera must stay plugged in with the page open and the screen on (phone browsers stop the camera when the screen turns off); on battery it records at 720p, 10 fps, and its battery shows in Health.

Android phones can instead run the app in `android/` (see android/README.md), which keeps recording with the screen off.

### The web app (`web/`)

One Leptos (Rust to wasm) app for both modes, about 250 KB compressed:
- **Camera** (`/camera`): any browser with a camera records the same way the kitchen does. Its own detector in wasm, WebCodecs encoding (H.264; VP9 or AV1 when every viewer plays it and the hardware encodes it), periods with pre-roll in a persistent outbox (OPFS), upload to the agent with resume after any outage, live view on demand. Browsers allow cameras only on HTTPS pages, so camera mode is served by the server. Not yet: audio, and the "video between periods" setting.
- **Watch** (`/watch`): on the LAN straight from the agent (WebRTC, or the agent's own page), outside through the server after login.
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
- `crates/camcore`: the recording core of every camera (browser, Android, Linux); natively also the outbox on disk, the camera's key and the link to the agent.
- `crates/homecamd`: one program per role (`src/bin/`), each with its folder: `home/` (`homecamd-agent`; WebRTC sessions in `home/rtc.rs`), `cloud/` (`homecamd-server`), `recaps/` (`homecamd-recaps`), `camera/` (`homecamd-camera`); shared in `common/`: `acme.rs` (certificates, TLS), `auth.rs` (passwords, TOTP, address proofs), `sync.rs` (piece exchange, queries), `live.rs` (live fan-out), `floor.rs` (disk floor), `marks.rs` (approvals, recap days), `cli.rs`.
- `web/`: the browser app (camera, viewer), see above.
- `eval/`: detection scoring (`score`).

- `cargo test`: synthetic scenes (lamp on/off, sunset, uneven lamp, exposure pumping, blinking, night, things walking, things left behind, burned-in clock) and date parsing. Runs in about 1 s.
- `eval/run.sh`: runs real kitchen footage through the cameras' recording (`homecamd-camera replay`) and scores against `eval/gold-kitchen.csv` (visits and sunlight windows checked by eye), plus nine generated light-change clips. Takes a few minutes; fails if results drop below the baseline (27/29 visits, 0 false alarms).

## Install (one time)

1. **Root part** (installs v4l2loopback and loads it as `/dev/video10` at boot):
   `sudo ~/projects/homecam/system/install-system.sh`
2. **Free the webcam:** close the Alfred camera tab in Chrome (or stop its camera).
3. **User part** (links and starts the systemd user units):
   `~/projects/homecam/install.sh`
4. **Reopen the Alfred camera page** and choose **Kitchen Cam** as the camera in Alfred's camera settings. Check the live view from the phone app.
5. Open http://127.0.0.1:8765. After about 10 minutes the first segment shows on the timeline.

Checks: `systemctl --user status homecam-recorder` · `journalctl --user -u homecam-recorder -f` · `ffplay /dev/video10`

Dry run without the camera: `HOMECAM_TEST=1 HOMECAM_ENV=/some/test.env bin/homecam-record`, which uses a test pattern and writes no loopback output.

Tuning: if the motion list is noisy (auto-exposure, light changes), raise `MOTION_THRESHOLD` (e.g. 0.04) and run `systemctl --user restart homecam-recorder`.
Size: about 5–6 GB/day, so about 150–190 GB for 30 days.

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
