# QA specs: the full regression

What "everything still works" means, case by case. Originally written 2026-12-13 (A–J) and expanded
2026-12-27 (K–Q) to cover the December 2026 redesign, five-language localization, Wi-Fi/ONVIF
cameras, multi-computer failover, cloud homes, one-way voice, object recognition, recap
emails, plans/billing, and Windows/Pi support. Results of each run go in [QA.md](QA.md); this
file only says what to test and what must happen. Add a case whenever a feature lands or a bug is
found (the bug's case stays, as a regression check).

## Where tests run

| Env | What | How to reach it |
|---|---|---|
| **AUTO** | The code's own checks | `./check.sh` (linters for every file type, our own rules, all tests) |
| **PAIR** | A throwaway test server (`127.0.0.1:3095`) and home computer (`:3096` http, `:3097` https) from `target/release`, stores in `~/.cache/homecam-e2e-*`, headless Chrome with a fake camera playing kitchen footage | the QA harness scripts (outside the repo); both stopped by PID after |
| **HOME** | The kitchen, our real home: `homecam-computer` (`:8766`), `homecam-camera`, `homecam-recaps`, `homecam-prune.timer` | `http://home-computer:8766/watch`; `journalctl --user -u homecam-*` |
| **SRV** | Our server: `https://api.oldphonehomecam.com` (VPS, Caddy in front, `homecam-server` unit), linked to the kitchen | a browser outside the home network (or headless Chrome mapping the name to the VPS) |
| **EMU** | The Android app on the emulator (`emulator-5560`) | `adb`; the emulator reaches this machine as `10.0.2.2` |
| **PHONE** | The owner's phone with the app (a Pixel, Android 17), joined to HOME as "Phone" | `adb` over USB; settings a test changes are put back |
| **DEV** | Real devices: other phones, phone browsers, Safari, Firefox | by hand (the owner) |

Rules for HOME and SRV: they hold real footage. Tests there only read, watch, or do things that
are undone right after (a setting changed and put back). Never delete a real recording; deletes are
tested on PAIR. Kill test processes by the PID that owns the port, never by name.

Severity when a case fails: **High** (footage lost, silent failure, a security hole, a core
feature broken), **Medium** (a feature broken with a workaround, wrong information), **Low**
(wording, layout).

## A. Build and code checks

| # | Case | Env | Expected |
|---|---|---|---|
| A1 | `./check.sh` | AUTO | "check: all good" |
| A3 | `web/build.sh` | AUTO | `web/dist` built; the app is about 330 KB compressed |
| A4 | The Android APK builds (`build-rust.sh`, `gradlew assembleRelease`) | AUTO | `app-release.apk` built |
| A5 | The server builds for the VPS (glibc 2.39) | AUTO | the binary runs there (`--help` or the unit starts) |

## B. Linux camera (`homecamd camera`, the kitchen)

| # | Case | Env | Expected |
|---|---|---|---|
| B1 | Running, connected | HOME | unit active; log "connected to Home"; Health lists Kitchen online with a recent picture |
| B2 | Recordings with pre-roll and post-roll | HOME | a recent recording's video starts about 10 s before its first movement and ends about 5 s after; the record has a picture |
| B3 | One still a minute between recordings | HOME | stills in the store about 60 s apart for the last hour |
| B4 | Home computer restart | HOME | the camera says "not connected … retrying", then "connected" within about 10 s; no piece lost (outbox empties) |
| B5 | Resource use | HOME | the camera stays near 10% of a core and under 300 MB |
| B6 | Outbox delivers after an outage | PAIR | camera recording while its home computer is down for a minute: pieces wait, and arrive once the home computer is back |

## C. Home computer (`homecamd computer`)

| # | Case | Env | Expected |
|---|---|---|---|
| C1 | Starts on its store | HOME, PAIR | "home computer for home … store …"; `homecam.json` names the home; the LAN page answers |
| C2 | The index matches the files | HOME | counts by kind look sane; every recording has a record and a picture; no file missing for a sampled recording |
| C3 | Disk floor | HOME | free space is above the floor (larger of 10% and 20 GB), as Health says |
| C4 | Days limit (Video kept) | PAIR | a days limit removes older video, keeps the list and pictures |
| C5 | Health on the LAN | HOME | home computer started time, disk, server link up with its count to send, each camera, "At home" links |
| C6 | Approval | PAIR | a new camera waits ("pending") until the owner approves; then its video arrives |
| C7 | Remove a camera | PAIR | gone from the list; its connection is cut off at once |
| C8 | Owner login on the LAN | PAIR | wrong password refused; right one gives owner actions; the login survives a reload (30 days) |
| C9 | Login rate limit | PAIR | after 5 wrong tries, a 429 with a wait, even for the right password |
| C10 | Size caps and bad pieces | PAIR | an oversized piece is refused before upload; a piece whose bytes don't match its hash is dropped and logged |
| C11 | Unknown or broken messages | PAIR | ignored; the connection goes on |
| C12 | LAN-only rule | PAIR | a no-login connection from outside the home computer's subnet gets nothing |
| C13 | Delete reaches everywhere | PAIR | an owner delete removes the recording on the home computer, the server and the camera; a store that was away catches up when it returns |

## D. Recaps (`homecamd recaps`)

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
| E4 | Home computer link | SRV | the kitchen home computer says "linked"; Health shows "Server linked"; the count to send drains to 0 |
| E5 | Wrong home computer token | PAIR | refused (401) after a delay; nothing stored |
| E6 | What is forwarded follows Video kept | SRV, PAIR | Home only: the list, pictures, stills and recaps go to the server, the video does not |
| E7 | **Watch a past recording from outside** (video kept at home only) | SRV, PAIR | it plays: the server asks the home computer and passes the video through, keeping nothing. If the home computer is offline: a clear message, never endless loading |
| E8 | Watch a past recording from outside (video kept on the server) | PAIR | it plays from the server's copy, also while the home computer is offline |
| E9 | Watch a past recording kept on the camera only | PAIR | it plays through home computer and server from the camera; camera offline: "on the camera, offline" |
| E10 | Live from outside | SRV | live starts within a few seconds; video plays |
| E11 | Health from outside | SRV | the home computer's last report (fresh within a minute) plus the server's disk; cameras offline when the home computer is away |
| E12 | Server restart | PAIR | the home computer links again within seconds; nothing lost |
| E13 | Home computer offline | PAIR | outside view shows the home offline and its cameras offline; past recordings kept on the server still play |
| E14 | Owner actions from outside | PAIR | rename a camera, change Video kept, approve: they reach the home computer; refused without login |
| E15 | Joining a camera through the server | PAIR, EMU | `/api/homes` lists the home with its LAN addresses; `/api/join` approves the camera on the home computer now, or when the home computer links |
| E16 | Other homes on the VPS | SRV | Caddy's other homes answer as before (the homecam block is the only change) |
| E17 | Deploy | SRV | the server deploy builds, copies, restarts, and `/api/me` answers |

## F. Viewer (the web app's watch mode)

| # | Case | Env | Expected |
|---|---|---|---|
| F1 | Home list | HOME, SRV | the home with Health and Video kept; camera cards with their latest picture, online first |
| F2 | Days | HOME, SRV | ‹ day / day › move through days in the home's timezone; days without footage say so |
| F3 | Recordings | HOME, SRV | each recording: time, length, picture with movement boxes |
| F4 | Play a recording | HOME, SRV | plays from the start to the end without stalls; another recording switches cleanly |
| F5 | A recording across a recording segment boundary | HOME | one timeline, no jump back |
| F6 | Save a recording | HOME, SRV | one MP4 that plays in a normal player |
| F7 | Live | HOME, SRV | live starts; "Live" pressed again or leaving stops the camera's stream within a second |
| F8 | Live with the camera gone | PAIR | after 8 s with no frame: says so, never a frozen "live" |
| F9 | Link lost | PAIR | "connection lost", reconnects by itself (LAN: keeps trying the home computer and offers the login) |
| F10 | Camera settings | PAIR | name, quality, keep override saved and applied by the camera |
| F11 | Video kept panel | SRV, PAIR | shows the home's places and days; Save changes it on the home computer |
| F12 | Old camera ("Kitchen (before Dec 12)") | HOME, SRV | its past days and recaps still browse and play |
| F13 | Phone size | HOME | usable at a phone's width (Pixel 7) |
| F14 | Times | PAIR | in the home's timezone, whatever the browser's |

## G. Browser camera (`/camera`)

| # | Case | Env | Expected |
|---|---|---|---|
| G1 | Camera on the home computer's HTTPS page | PAIR | finds the home, waits for approval, records recordings with pre-roll, uploads |
| G2 | Reload mid-recording | PAIR | the recording closes with all its chunks |
| G3 | Camera track ends | PAIR | stops and says why within 16 s |
| G4 | Second tab | PAIR | "⚠ This browser already runs a camera in another tab. Use that tab, or close it and try again." |
| G5 | Home computer away | PAIR | records into the outbox; delivers when the home computer is back |
| G6 | Start twice, Stop | PAIR | one connection; Stop resets the status |
| G7 | Real phone browsers, Safari, Firefox | DEV | by hand |

## H. Android app

Run on PHONE unless marked EMU. `adb` is `~/Android/sdk/platform-tools/adb`. A case that changes
the phone (rotation, permission, Wi-Fi, battery, clock) puts it back after. Pri 1 = footage lost
or a silent failure if it breaks; run those first.

### H-a. First run and joining

| # | Case | Pri | How | Expected |
|---|---|---|---|---|
| H1 | Install and start with the home computer found | 1 | `adb install -r`; open | connects; the owner approves; video arrives |
| H2 | Home computer not found, phone joined before | 1 | home computer stopped; Start | starts after 10 s, records into itself, sends once the home computer is back |
| H3 | Home computer not found, new phone | 2 | `pm clear com.oldphonehomecam.app`; home computer stopped | offers the server; login, pick the home, joined; keeps looking for the home |
| H4 | Join while the home computer is down | 2 | as H3 | the approval lands when the home computer links; video arrives after |
| H8 | Found on this Wi-Fi | 1 | `pm clear`; open on the home Wi-Fi | "Looking for your home on this Wi-Fi…", then "Found <home> on this Wi-Fi (<ip>)." in a few seconds; only the name is typed |
| H9 | Nothing announces | 2 | home computer stopped, or mDNS blocked | after 8 s "Couldn't find a home on this Wi-Fi. Type the home computer's address." and the field shows |
| H10 | Announced but the port is closed (firewall) | 2 | `ufw deny` 8766 for a moment | Start waits 10 s, then the server offer; no endless "Looking…" |
| H11 | Two homes on one Wi-Fi | 3 | a second test home computer with another name | the found line names one; "Enter the address yourself" reaches the other; never joins a home without showing its name |
| H12 | Typed address forms | 2 | `192.168.x.y`, `:8766`, `http://…/`, `homecam-home.local`, an `https://` address, junk | the plain ones work; https and junk get a clear error, not a hang |
| H13 | Camera name | 3 | empty, 61 characters, emoji, `<b>x</b>`, same name as another camera | empty and too long refused under the field; the rest shown as typed on the watch page, never as HTML |
| H14 | Server path errors | 2 | wrong password, 2FA on and off, wrong code, server down, no homes, two homes | each says what to do; "Which home?" lists both; the password field is cleared after |
| H15 | Owner refuses or removes the camera | 1 | Remove on the watch page while it waits, and while it records | the phone says the home refused it, stops sending, keeps nothing secret; Start again asks for approval again |
| H16 | Change the home address | 3 | joined; "Change the home address"; another address | the new address is used; the old home sees the camera offline |
| H17 | App data cleared | 3 | `pm clear com.oldphonehomecam.app` | a new camera id: the watch page shows a new camera waiting; the old card stays offline (Remove or Retired) |

### H-b. Permissions

| # | Case | Pri | How | Expected |
|---|---|---|---|---|
| H18 | Camera: Only this time | 2 | choose it; leave the app; come back | the app asks again (the hint said so); a running camera keeps recording until stopped |
| H19 | Camera refused, then refused for good | 2 | Don't allow twice | "homecam can't use the camera" with Open settings, which opens the app's page |
| H20 | Camera taken away while it records | 1 | `pm revoke com.oldphonehomecam.app android.permission.CAMERA` | no crash loop; on open: "The camera stopped by itself. Android stopped it…"; the owner sees it offline |
| H21 | Notifications refused (Android 13+) | 1 | refuse at Start | the notice "Notifications are off for homecam." with Allow notifications; it still records |
| H22 | Battery: Let it run in the background | 2 | tap it; allow and refuse | the notice goes once allowed; stays (no nagging loop) when refused |

### H-c. Recording and the camera

| # | Case | Pri | How | Expected |
|---|---|---|---|---|
| H23 | Movement makes a video | 1 | wave in front of it | "Recording a video", then a recording on the watch page with picture and video that plays |
| H24 | Turning the phone | 1 | `cmd window fixed-to-user-rotation enabled`; `cmd window user-rotation lock 0..3` | the screen follows; videos upright (standing 1080×1440); a turn opens no recording; a turn mid-video lands when it ends and the video decodes to the end |
| H25 | Another app takes the camera | 1 | open the Camera app while it records | not a frozen silent camera: it says the camera is busy or stopped, the owner sees it, and it comes back (or says how) when the other app closes |
| H26 | Phone call or video call | 2 | call the phone; a video call app | as H25 for the call; recording resumes after |
| H27 | Switch lens | 3 | Switch to front / back before Start | the picture changes; front video is upright and named in Details; the switch is hidden while on |
| H28 | No camera / camera busy before Start | 3 | EMU without camera; another app holding it | "No camera found" / "The camera is busy" with Try again |
| H29 | Owner changes settings while it records | 2 | quality, fps, pictures between, keep | applied when the open video ends; that video stays one size and plays |
| H30 | Pictures between videos | 3 | "a picture every N s" | stills arrive at that rate, right side up |
| H31 | Low light and a bright window | 3 | lights off / point at a window | no endless video from noise or exposure; the picture is usable |
| H32 | Long movement | 2 | a fan or TV in view for 15 min | recordings are capped and cut, not one endless video held on the phone |

### H-d. Screen off, power and heat

| # | Case | Pri | How | Expected |
|---|---|---|---|---|
| H5 | Screen off, Doze | 1 | screen off; `dumpsys deviceidle force-idle` 30 min | keeps recording and sending; the notification stays |
| H6 | On battery | 2 | `dumpsys battery unplug` | 720p, 10 fps; "On battery: it records at lower quality."; battery in Health |
| H33 | Low battery | 2 | `dumpsys battery set level 15` | "The battery is low (15%)." |
| H34 | Hot | 2 | `cmd thermalservice override-status 3` | "This phone is hot." and lower quality; back when cooled |
| H35 | Battery Saver on | 2 | Settings, Battery Saver | keeps recording (or says why not) |
| H36 | App standby: restricted | 1 | `am set-standby-bucket com.oldphonehomecam.app restricted` | keeps recording, or the screen says Android limits it, with the fix |
| H37 | All night on the charger | 1 | 8 h plugged in, screen off | no gaps in stills; no crash; the phone stays below hot |
| H38 | Battery runs out, phone off | 2 | by hand | the owner sees it offline; the videos it held go once it's back on and started |

### H-e. Network

| # | Case | Pri | How | Expected |
|---|---|---|---|---|
| H39 | Wi-Fi drops while recording | 1 | `svc wifi disable` for 2 min | "Can't reach the home computer… sends the videos when it's back"; all of it arrives after |
| H40 | Long outage, outbox fills | 1 | Wi-Fi off for hours with movement | oldest dropped at the cap with a clear count; the phone never fills up |
| H41 | Home computer restarts | 1 | `systemctl --user restart homecam-computer` | reconnects in seconds; nothing lost |
| H42 | The home computer's address changes | 1 | DHCP or the laptop on another network | the joined phone finds the home again by itself (the announcement or the server), not stuck on "Can't reach" |
| H43 | Phone away on mobile data | 2 | Wi-Fi off, data on | records into itself; nothing sent over data unless the home is reachable; sends on return |
| H44 | Guest Wi-Fi with client isolation | 3 | a guest network | says it can't find or reach the home, with the next step |
| H45 | VPN on the phone | 3 | a VPN app | finding and reaching the home still work, or it says why |

### H-f. Lifecycle

| # | Case | Pri | How | Expected |
|---|---|---|---|---|
| H46 | Swiped away from recents | 1 | swipe the app away while on | keeps recording; the notification stays |
| H47 | Force stop | 2 | App info, Force stop | stops; the owner sees it offline; the next open shows it off, not a ghost "on" |
| H48 | Killed for memory | 1 | `am kill com.oldphonehomecam.app` with the screen on another app | comes back or stops cleanly with a reason; never a crash loop; the open video isn't lost |
| H49 | App updated while on | 1 | `adb install -r` while recording | after the update the screen says it's off and why; the open video isn't lost |
| H50 | Phone restarts | 1 | reboot | decide: starts by itself, or the owner and the phone show it off; today nothing starts |
| H51 | Stop from the notification | 1 | Stop camera in the shade | stops at once; the screen shows "The camera is off." |
| H52 | Start twice fast, Stop then Start | 2 | double tap | one recording camera; the home computer sees one connection |
| H53 | Dark/light switch, font size, display size | 3 | Quick settings; Display size largest; Font 200% | no restart of a running camera; nothing cut off; Stop always on screen |
| H54 | Split screen and pop-up window | 3 | open in split screen | layout holds; the camera keeps running when the other app takes focus |
| H55 | TalkBack | 3 | TalkBack on | every control named; status read out when it changes |

### H-g. Seen from the home

| # | Case | Pri | How | Expected |
|---|---|---|---|---|
| H56 | Live view of the phone | 1 | open it on the watch page | live in seconds; "Someone is watching" on the phone; it ends when the viewer leaves |
| H57 | Tall video in the viewer | 2 | a standing phone's recording | plays whole with bars on the sides; the card picture is cropped, not stretched; recap tile not stretched |
| H58 | Health shows the phone | 2 | battery, on battery, hot | Health lines match the phone's Details |
| H59 | Owner renames the camera | 3 | rename on the watch page | the phone's screen and notification use the new name |
| H60 | Retired camera starts again | 3 | Retired, then Start on the phone | decide: it comes back as active, or is refused with words |
| H7 | Real phone with `https://api.oldphonehomecam.com` | 2 | away from home, through the server | the owner's test |

## I. Security

| # | Case | Env | Expected |
|---|---|---|---|
| I1 | Owner actions without login | PAIR, SRV | refused on the LAN and outside |
| I2 | A camera files pieces under another camera's id | PAIR | refused |
| I3 | Keyless or wrongly signed camera Hello | PAIR | refused |
| I4 | Secrets | HOME, SRV | `cloud.env` mode 600; the token never in logs; the server's store and env readable only by their users |
| I5 | Cleartext | EMU | the app allows plain HTTP only to the emulator host and localhost |
| I6 | A fake home announced on the Wi-Fi | PHONE | another machine announces `_homecam._tcp` with the same name: a new phone shows the address it found and never joins anything without the owner seeing it; a joined phone keeps its home |
| I7 | The phone's camera key and server login | PHONE | the key and cookie stay in the app's private folder, left out of backups and device transfer; `adb backup` gets neither |

## J. Operations

| # | Case | Env | Expected |
|---|---|---|---|
| J1 | Units | HOME | home computer, camera, recaps, viewer active; prune timer waiting; no failed unit |
| J2 | Old recordings viewer | HOME | `http://127.0.0.1:8765` lists and plays the old 24/7 recordings |
| J3 | Prune | HOME | old 24/7 recordings older than 30 days are gone; nothing newer |
| J4 | Server unit | SRV | active, restarts on failure, runs as `homecam`, logs clean |
| J5 | Disk on the VPS | SRV | well above the floor |

## K. First-run setup and December 2026 redesign (`10-redesign.md`)

| # | Case | Env | Expected |
|---|---|---|---|
| K1 | First-time LAN setup (`/setup`) | PAIR | Fresh home computer without owner password: empty name, short password (<10 chars), and mismatch show inline `⚠` errors keeping input; valid setup shows `"{name} is ready"` and sets `no_owner: false` |
| K2 | Unprotected LAN health warning | PAIR | Before password is set: Health headline shows `"Anyone on this Wi-Fi can add a camera"`; owner settings prompt to set it on `localhost:8766` |
| K3 | Start page (`/`) offline honesty (`P1`) | PAIR | At home with home computer down: shows LAN offline strip, never falls back to the cloud start page |
| K4 | Health headline priority (`M1–M4`) | PAIR | Priority holds: Checking → Not known (grey ring) → Plan ended → Home computer offline (+ cloud cameras still work) → No video kept → N offline → No picture → Viewing used up → No owner password → All N cameras are on + Last movement |
| K5 | Timeline picking and anti-jump (`T1–T7`, `R7`) | PAIR | <6 videos today appends Yesterday until 6; >12 videos shows 3/hour + `"N more"` with newest 6 always shown; new video arriving while scrolled shows `"N new"` pill without jumping; hidden >30 min refreshes Today |
| K6 | Save-on-tap (`R5`) and Undo (`R6`) | PAIR | Settings choices update immediately, coalesce rapid edits, show `"Saving…"` → `"✓ Saved · Undo"`, and Undo restores; offline camera says `"gets it when it's back"`; connection lost says `"Not known if it was saved"`; 15 s shows `"No answer yet"` |
| K7 | Destructive confirms & unsaved guard (`R6`) | PAIR | Reducing retention days, dropping Cloud (with cloud-only camera warning), deleting video/home/account, removing camera: asks once with focus on `"Keep it"`, `Escape` cancels, no Undo after; leaving dirty password/Wi-Fi form shows `"Unsaved changes"` |
| K8 | Navigation stack & keyboard (`R4`, `K`, `A3`) | PAIR | Back / `Escape` unwinds topmost layer (confirm → modal → full screen → sub-screen → overview); `Space`, `←`/`→` (10 s), `Shift+←`/`→` (Earlier/Later), `F` work; focus moves to `h1` on screen change and never falls to nothing |
| K9 | Responsive & large text (`A1–A2`) | PAIR | 320 px, 360 px, 412 px, landscape phone (`<30rem` tall), 1440 px desktop, and `1.3×`/`1.8×` font scale: zero horizontal scroll, sticky bars `<=40% svh`, tap targets `>=44 px`, columns adapt (`3→2→1`) |

## L. Five-language localization (`en`, `es`, `pt-BR`, `de`, `fr`)

| # | Case | Env | Expected |
|---|---|---|---|
| L1 | Automated key, placeholder & XML parity | AUTO | All 1,082 web keys and 170+ Android entries across all 5 languages have 100% `{placeholder}` and `%1$s` parity, exact leading/trailing spaces and `⚠`/`✓`/`●` symbols, valid XML, and zero `!`/`...`/forbidden words |
| L2 | Web language switching & persistence | PAIR, SRV | Switching `Español`, `Português`, `Deutsch`, `Français`, `English`, `Automatic` in Settings updates `<html lang>`, persists `homecam.lang`, translates 100% of screens, and `Automatic` follows `navigator.languages` |
| L3 | Android ↔ WebView two-way sync | PHONE | Changing language in Settings tab switches both WebView and native tabs/Camera/notifications (staying on Settings tab while recording); changing Android 13+ System Settings → App Languages updates WebView too; switching `Automatic ↔ phone's own language` reloads WebView cleanly |
| L4 | Android 8–12 locale persistence | PHONE | Chosen language persists across app restarts via `AppLocalesMetadataHolderService` (`autoStoreLocales=true`) |
| L5 | Plurals, gender & locale formatting | PAIR | `0`/`1`/`2`/`5` counts (cameras put away, new videos, day counts, recap seconds, retention days, French `0` singular), localized GB/MB separators (`1,234.5 GB` / `1.234,5 GB` / `1 234,5 Go`), Thursday-aligned weekdays, and 12h/24h clock render accurately |
| L6 | Mobile overflow audit in all 5 languages | PAIR | `.seg` choice grids (`Automatisch`/`Automatique`/`Português`), headers, notices, and modals at 320/360/412 px have zero text overflow or clipping |
| L7 | Web ↔ Android quoted UI label parity | PAIR, PHONE | Every quoted button in Web `Add a camera` instructions matches the Android app's actual translated button label verbatim in all 5 languages |

## M. Ready-made Wi-Fi / ONVIF / RTSP cameras

| # | Case | Env | Expected |
|---|---|---|---|
| M1 | Discovery & manual RTSP add | PAIR | WS-Discovery lists cameras; manual IP and `rtsp://` URL connect, show live preview, and add camera cleanly |
| M2 | Bad login & 5-minute lockout backoff | PAIR | Wrong camera username/password gives clear error; offline retries back off to 5 minutes after refused login |
| M3 | Passthrough ("encode once") vs re-encode | PAIR | Standard H.264 stream kept verbatim (~2% CPU); non-H.264 or resized stream falls back cleanly to re-encode |
| M4 | Credential privacy | PAIR | Credentials stay in `<store>/wifi-cameras/<id>/camera.json` (`0600`), never sent to cloud or spare computers, and stripped from ffmpeg args/logs |

## N. Several home computers (main + spare failover)

| # | Case | Env | Expected |
|---|---|---|---|
| N1 | Join spare & 4-digit SAS verification | PAIR | `./install.sh --join` shows matching 4-digit code; Turn away (`No`) refuses; Approve (`Let it in`) syncs recordings, settings, certs, and cloud link |
| N2 | Main outage & automatic failover | PAIR | Killing main computer causes spare to take charge within ~30 s; cameras re-home without re-approval and upload buffered outbox; Health names the spare that took over |
| N3 | Main return & split-brain merge | PAIR | Main catches up missed recordings before taking charge again; isolated split-brain recordings merge with zero duplicates and newest settings win |
| N4 | Promote main & take out computer | PAIR | `"Make it the main computer"` hands over cleanly; `"Take it out"` revokes credentials/access while leaving local recordings intact |

## O. Talking through a camera & object recognition (`homecamd-recognition`)

| # | Case | Env | Expected |
|---|---|---|---|
| O1 | Hold-to-talk & tap-to-talk | PAIR, PHONE | Hold >0.5 s or tap-to-start/tap-to-send plays on camera speaker (`"✓ Played on <name>."`); <0.4 s rejected as too short; 30 s cap auto-sends; nothing saved |
| O2 | Volume & 3-note chime test | PAIR, PHONE | Volume slider applies; `"Play a test sound"` plays 3 rising notes; Android sets media volume while playing |
| O3 | Voice edge cases & gates | PAIR | Concurrent talk returns busy message; plain HTTP explains HTTPS mic rule; untapped browser camera asks `"Let it speak"`; non-owner & legacy cameras hide Talk |
| O4 | Object recognition (`homecamd-recognition`) | PAIR, HOME | Per-camera toggle runs locally (pictures never leave home), labels Person/Pet/Bird/Vehicle, boosts recap ranking, hidden on cloud-only cameras, and recovers cleanly if worker crashes |

## P. Cloud cloud mode, places, recap emails, plans & Play compliance

| # | Case | Env | Expected |
|---|---|---|---|
| P1 | Cloud home (no home PC) | PAIR, SRV | Android camera paired via QR uploads straight to server/S3; live and playback work without a home computer |
| P2 | Camera place detection (`place_asks`) | PAIR | Newly approved cloud camera from a different public IP triggers `"Is it in another place?"`; moving transfers camera + recordings to the target/new home |
| P3 | Daily recap emails (Resend) | PAIR, SRV | 08:00 home-timezone email with active day's links and account's 12h/24h clock; quiet day sends nothing; toggle off and custom recipient respected |
| P4 | Plan states & quotas | PAIR | `free` blocks outside watching (LAN still free); `read_only` grants 30-day watch/download grace with no new recording/live/edits; exhausted monthly egress stops outside viewing until 1st of next month while recording and LAN stay unaffected |
| P5 | Google Play compliance (`in_app()`) | PAIR, PHONE | Inside Android WebView (`AndroidHomecam` present), plan names, upgrade prompts, and external payment links are hidden (`"This account is paused"` instead of `"Your plan ended"`) |
| P6 | Password change, logout others & GDPR | PAIR | Password change syncs to linked home computers, ends the other browsers' logins, and leaves cameras recording; `"Download my data"` exports JSON; `"Delete my account"` warns if paid plan is active and erases S3 + local + SQLite |
| P7 | Stripe webhooks & pre-payment claim | PAIR | Invalid signature and >5 min replay rejected; duplicate `event.id` deduplicated; `pending_plans` claimed on first Firebase sign-in |

## Q. Cross-browser, Windows, Raspberry Pi & deploy rollback

| # | Case | Env | Expected |
|---|---|---|---|
| Q1 | Cross-browser matrix | DEV | Chrome, Edge, Firefox, Safari (macOS + iOS): watch, live, Save MP4, PWA install; unsupported browser shows plain browser hint |
| Q2 | Zero-downtime deploy & rollback | SRV | Web-only `bin/deploy` switches with 0 server restart; server restart reconnects cameras in ~2 s and auto-rolls back if health fails; `bin/deploy rollback` restores prior release |
| Q3 | Server maintenance (`sweep`, `reconcile`) | SRV | `as sweep` enforces retention/grace/S3 drain; `as reconcile` repairs any drift cleanly |
| Q4 | Windows home computer & 64-bit Raspberry Pi | DEV | Windows installer (`homecamd service`) starts on boot, survives logoff, opens LAN-only firewall; 64-bit Pi (`rpicam-vid` + USB disk) records cleanly |
