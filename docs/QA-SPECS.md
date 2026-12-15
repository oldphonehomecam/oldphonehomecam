# QA specs: the full regression

What "everything still works" means, case by case. Written 2026-12-13, before round 3 (the first
regression with our server, `api.oldphonehomecam.com`, linked to the kitchen). Results of each run go in
[QA.md](QA.md); this file only says what to test and what must happen. Add a case whenever a
feature lands or a bug is found (the bug's case stays, as a regression check).

## Where tests run

| Env | What | How to reach it |
|---|---|---|
| **AUTO** | The code's own checks | `./check.sh` (fmt, strict clippy on the workspace, the web app and Android's camcore, all tests); `eval/run.sh` (detection on real kitchen footage) |
| **PAIR** | A throwaway test server (`127.0.0.1:3095`) and agent (`:3096` http, `:3097` https) from `target/release`, stores in `~/.cache/homecam-e2e-*`, headless Chrome with a fake camera playing kitchen footage | the QA harness scripts (outside the repo); both stopped by PID after |
| **HOME** | The kitchen, our real home: `homecam-agent` (`:8766`), `homecam-camera`, `homecam-recaps`, `homecam-viewer` (`:8765`, old recordings), `homecam-prune.timer` | `http://home-computer:8766/watch`; `journalctl --user -u homecam-*` |
| **SRV** | Our server: `https://api.oldphonehomecam.com` (VPS, Caddy in front, `homecam-server` unit), linked to the kitchen | a browser outside the home network (or headless Chrome mapping the name to the VPS) |
| **EMU** | The Android app on the emulator (`emulator-5560`) | `adb`; the emulator reaches this machine as `10.0.2.2` |
| **DEV** | Real devices: a phone with the app, phone browsers, Safari, Firefox | by hand (the owner) |

Rules for HOME and SRV: they hold real footage. Tests there only read, watch, or do things that
are undone right after (a setting changed and put back). Never delete a real period; deletes are
tested on PAIR. Kill test processes by the PID that owns the port, never by name.

Severity when a case fails: **High** (footage lost, silent failure, a security hole, a core
feature broken), **Medium** (a feature broken with a workaround, wrong information), **Low**
(wording, layout).

## A. Build and code checks

| # | Case | Env | Expected |
|---|---|---|---|
| A1 | `./check.sh` | AUTO | "check: all good": fmt clean, no clippy warning (pedantic and nursery, newest stable), every test passes |
| A2 | `eval/run.sh` | AUTO | At or above the baseline: 27/29 kitchen visits, 0 false alarms, the light-change clips quiet |
| A3 | `web/build.sh` | AUTO | `web/dist` built; the app is about 330 KB compressed |
| A4 | The Android APK builds (`build-rust.sh`, `gradlew assembleRelease`) | AUTO | `app-release.apk` built |
| A5 | `bin/deploy-server` builds for the VPS (glibc 2.39) | AUTO | the binary runs there (`--help` or the unit starts) |

## B. Linux camera (`homecamd-camera`, the kitchen)

| # | Case | Env | Expected |
|---|---|---|---|
| B1 | Running, connected | HOME | unit active; log "connected to Home"; Health lists Kitchen online with a recent picture |
| B2 | Periods with pre-roll and post-roll | HOME | a recent period's clip starts about 10 s before its first movement and ends about 5 s after; the record has a picture |
| B3 | One still a minute between periods | HOME | stills in the store about 60 s apart for the last hour |
| B4 | Agent restart | HOME | the camera says "not connected … retrying", then "connected" within about 10 s; no piece lost (outbox empties) |
| B5 | Resource use | HOME | the camera stays near 10% of a core and under 300 MB |
| B6 | Outbox delivers after an outage | PAIR | camera recording while its agent is down for a minute: pieces wait, and arrive once the agent is back |

## C. Agent (`homecamd-agent`)

| # | Case | Env | Expected |
|---|---|---|---|
| C1 | Starts on its store | HOME, PAIR | "agent for site … store …"; `homecam.json` names the home; the LAN page answers |
| C2 | The index matches the files | HOME | counts by kind look sane; every period has a record and a picture; no file missing for a sampled period |
| C3 | Disk floor | HOME | free space is above the floor (larger of 10% and 20 GB), as Health says |
| C4 | Days limit (Video kept) | PAIR | a days limit removes older video, keeps the list and pictures |
| C5 | Health on the LAN | HOME | agent started time, disk, server link up with its count to send, each camera, "At home" links |
| C6 | Approval | PAIR | a new camera waits ("pending") until the owner approves; then its video arrives |
| C7 | Remove a camera | PAIR | gone from the list; its session is cut off at once |
| C8 | Owner login on the LAN | PAIR | wrong password refused; right one gives owner actions; the session survives a reload (30 days) |
| C9 | Login rate limit | PAIR | after 5 wrong tries, a 429 with a wait, even for the right password |
| C10 | Size caps and bad pieces | PAIR | an oversized piece is refused before upload; a piece whose bytes don't match its hash is dropped and logged |
| C11 | Unknown or broken messages | PAIR | ignored; the session goes on |
| C12 | LAN-only rule | PAIR | a no-login session from outside the agent's subnet gets nothing |
| C13 | Delete reaches everywhere | PAIR | an owner delete removes the period on the agent, the server and the camera; a store that was away catches up when it returns |

## D. Recaps (`homecamd-recaps`)

| # | Case | Env | Expected |
|---|---|---|---|
| D1 | Each finished day has a recap | HOME | every day with footage up to yesterday has a recap picture, and a video (90 days) |
| D2 | Shown in the viewer | HOME, SRV | at the top of the day: the picture, playable video, Save and Share |
| D3 | Rebuild on delete or late footage | PAIR | the day is rebuilt with a higher `seq`; the disk floor never rebuilds |
| D4 | Never slows recording | HOME | runs at low priority; the camera's log shows no gaps during a pass |

## E. Server (`homecamd-server`, `api.oldphonehomecam.com`)

| # | Case | Env | Expected |
|---|---|---|---|
| E1 | HTTPS and the app | SRV | a valid Let's Encrypt certificate; `/watch` loads; `/api/me` says `{"owner":false}` before login |
| E2 | Owner login | SRV | a wrong password is refused; the right one logs in; the cookie is HttpOnly, Secure, SameSite=Strict |
| E3 | Login rate limit | PAIR (not on SRV: it locks the real owner out) | 429 after 5 wrong tries |
| E4 | Agent link | SRV | the kitchen agent says "linked"; Health shows "Server linked"; the count to send drains to 0 |
| E5 | Wrong agent token | PAIR | refused (401) after a delay; nothing stored |
| E6 | What is forwarded follows Video kept | SRV, PAIR | Home only: the list, pictures, stills and recaps go to the server, the video does not |
| E7 | **Watch a past period from outside** (video kept at home only) | SRV, PAIR | it plays: the server asks the agent and passes the video through, keeping nothing. If the agent is offline: a clear message, never endless loading |
| E8 | Watch a past period from outside (video kept on the server) | PAIR | it plays from the server's copy, also while the agent is offline |
| E9 | Watch a past period kept on the camera only | PAIR | it plays through agent and server from the camera; camera offline: "on the camera, offline" |
| E10 | Live from outside | SRV | live starts within a few seconds; video plays |
| E11 | Health from outside | SRV | the agent's last report (fresh within a minute) plus the server's disk; cameras offline when the agent is away |
| E12 | Server restart | PAIR | the agent links again within seconds; nothing lost |
| E13 | Agent offline | PAIR | outside view shows the home offline and its cameras offline; past periods kept on the server still play |
| E14 | Owner actions from outside | PAIR | rename a camera, change Video kept, approve: they reach the agent; refused without login |
| E15 | Joining a camera through the server | PAIR, EMU | `/api/homes` lists the home with its LAN addresses; `/api/join` approves the camera on the agent now, or when the agent links |
| E16 | Other sites on the VPS | SRV | Caddy's other sites answer as before (the homecam block is the only change) |
| E17 | Deploy | SRV | `bin/deploy-server` builds, copies, restarts, and `/api/me` answers |

## F. Viewer (the web app's watch mode)

| # | Case | Env | Expected |
|---|---|---|---|
| F1 | Home list | HOME, SRV | the home with Health and Video kept; camera cards with their latest picture, online first |
| F2 | Days | HOME, SRV | ‹ day / day › move through days in the home's timezone; days without footage say so |
| F3 | Periods | HOME, SRV | each period: time, length, picture with movement boxes |
| F4 | Play a period | HOME, SRV | plays from the start to the end without stalls; another period switches cleanly |
| F5 | A period across a recording segment boundary | HOME | one timeline, no jump back |
| F6 | Save a period | HOME, SRV | one MP4 that plays in a normal player |
| F7 | Live | HOME, SRV | live starts; "Live" pressed again or leaving stops the camera's stream within a second |
| F8 | Live with the camera gone | PAIR | after 8 s with no frame: says so, never a frozen "live" |
| F9 | Link lost | PAIR | "connection lost", reconnects by itself (LAN: keeps trying the agent and offers the login) |
| F10 | Camera settings | PAIR | name, quality, keep override saved and applied by the camera |
| F11 | Video kept panel | SRV, PAIR | shows the home's places and days; Save changes it on the agent |
| F12 | Old camera ("Kitchen (before Dec 12)") | HOME, SRV | its past days and recaps still browse and play |
| F13 | Phone size | HOME | usable at a phone's width (Pixel 7) |
| F14 | Times | PAIR | in the home's timezone, whatever the browser's |

## G. Browser camera (`/camera`)

| # | Case | Env | Expected |
|---|---|---|---|
| G1 | Camera on the agent's HTTPS page | PAIR | finds the home, waits for approval, records periods with pre-roll, uploads |
| G2 | Reload mid-period | PAIR | the period closes with all its chunks |
| G3 | Camera track ends | PAIR | stops and says why within 16 s |
| G4 | Second tab | PAIR | "⚠ This browser already runs a camera in another tab. Use that tab, or close it and try again." |
| G5 | Agent away | PAIR | records into the outbox; delivers when the agent is back |
| G6 | Start twice, Stop | PAIR | one session; Stop resets the status |
| G7 | Real phone browsers, Safari, Firefox | DEV | by hand |

## H. Android app

| # | Case | Env | Expected |
|---|---|---|---|
| H1 | Install and start with the agent found | EMU | connects; the owner approves; video arrives |
| H2 | Agent not found, phone joined before | EMU | starts after 10 s, records into itself, sends once the agent is back |
| H3 | Agent not found, new phone | EMU | offers the server; login, pick the home, joined; keeps looking for the home |
| H4 | Join while the agent is down | EMU | the approval lands when the agent links; video arrives after |
| H5 | Screen off, Doze | EMU | keeps recording |
| H6 | On battery | EMU | 720p, 10 fps; battery in Health |
| H7 | Real phone with `https://api.oldphonehomecam.com` | DEV | the owner's test |

## I. Security

| # | Case | Env | Expected |
|---|---|---|---|
| I1 | Owner actions without login | PAIR, SRV | refused on the LAN and outside |
| I2 | A camera files pieces under another camera's id | PAIR | refused |
| I3 | Keyless or wrongly signed camera Hello | PAIR | refused |
| I4 | Secrets | HOME, SRV | `agent.env` mode 600; the token never in logs; the server's store and env readable only by their users |
| I5 | Cleartext | EMU | the app allows plain HTTP only to the emulator host and localhost |

## J. Operations

| # | Case | Env | Expected |
|---|---|---|---|
| J1 | Units | HOME | agent, camera, recaps, viewer active; prune timer waiting; no failed unit |
| J2 | Old recordings viewer | HOME | `http://127.0.0.1:8765` lists and plays the old 24/7 recordings |
| J3 | Prune | HOME | old 24/7 recordings older than 30 days are gone; nothing newer |
| J4 | Server unit | SRV | active, restarts on failure, runs as `homecam`, logs clean |
| J5 | Disk on the VPS | SRV | well above the floor |
