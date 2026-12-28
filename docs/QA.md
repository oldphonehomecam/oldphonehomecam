# QA results

The cases every regression runs are in [QA-SPECS.md](QA-SPECS.md); this file keeps the results of each round.

## QA round 1 (2026-12-10)

Exploratory testing in headless Chrome against a test server and agent on the laptop, with a fake camera playing real kitchen footage, plus a scripted hostile LAN client. The kitchen recorder and its store were not touched. Plan: 28 cases in camera, viewer and agent/server groups; the ones run are below, the rest are listed at the end.

### Findings, most severe first

| # | Case | What happens | Severity | Fix direction |
|---|---|---|---|---|
| 1 | Camera page reloaded, closed or crashed during movement | The period's video (8 chunks, 3.7 MB in the test) stays on the device unsent and is deleted on the next Start. | High: footage lost exactly when something happens | Send chunks while the period is open (the record format already has `open` and `rev`); on start, finish leftover periods instead of deleting them |
| 2 | Camera track ends (unplugged, permission revoked, OS takes the camera) | The preview goes black, but the page keeps saying "recording … movement: recording", and viewers still see the camera online. | High: silent failure | Watch the track's `ended`/`mute`, stop the session, show it, and let the agent mark the camera as having a problem |
| 3 | Viewer loses its link (server or agent restart) during live view | The video freezes on the last frame, still labeled "live"; no reconnect. | High: a frozen frame looks like a quiet room | Show "connection lost", reconnect with backoff, and flag live video with no new frames for a few seconds |
| 4 | Two sessions with the same camera id (two `/camera` tabs in one browser, or a hostile LAN device) | Accepted; when one closes the agent marks the camera offline while the other is still recording. Live view can't reach it. A LAN device can also upload fake footage under any camera's id. | High | Camera identity: a non-extractable key per device and a challenge on Hello, with new cameras approved by the owner (pairing). Also refuse a second live session for one id |
| 5 | Periods have no maximum length | A camera facing a TV, a fan or trees keeps one period open for hours, held only on the device and outside the 2 GiB outbox cap. | High (follows from 1) | Cap a period (e.g. 10 min) and start a new one; fixed for free if chunks are sent as they are made |
| 6 | A piece announced as up to 512 MB | The agent buffers it in memory: 317 MB measured while one client sent 300 MB. Several pieces or sessions at once would crash a 1 GB agent. | High on a 1 GB machine | Size cap per kind (chunk 16 MB, picture/still 4 MB, init 64 KB) before answering Want; one piece in flight per session |
| 7 | The agent's LAN address is read once at start | After a DHCP renewal or Wi-Fi reconnect, WebRTC answers carry the old address (browsers can't connect) and the same-network check is wrong. | Medium-high on a laptop | Read it per session |
| 8 | Screen wake lock | Taken once; browsers drop it whenever the page is hidden, and it is never taken again. A phone's screen can then sleep and freeze the camera. | Medium-high | Take it again on `visibilitychange` |
| 9 | Hidden camera tab (not reproducible headless) | Frames come from a timer plus the `<video>` element; real browsers throttle both in hidden tabs, and phones freeze the page when the screen locks. | Medium-high, needs a real device | Frames from the track (`MediaStreamTrackProcessor` in a worker) where the browser has it; tell the user plainly what keeps a phone camera alive |
| 10 | LAN-only agent (the kitchen today) | No owner exists without a server, so nobody can delete a period or change a setting. Phones can't be cameras either: camera mode needs HTTPS, and the agent serves HTTP. | Medium: a platform gap | `homecamd agent password`; HTTPS on the LAN (certificate through the server's domain, or self-signed with pinning) |
| 11 | Double-click on Start | Two sessions start; the page ends up "recording" on a track that has ended. | Medium | Disable Start while starting |
| 12 | Stop | Status keeps "Agent: connected", the old periods count and "movement: recording". | Low | Reset the status on Stop |
| 13 | Owner password guessing | No limit or lockout (about 1 guess/s, because hashing is slow on purpose). Memory stays flat (53 MB under 40 parallel logins). | Medium | Per-address backoff and a global limit; encourage 2FA |
| 14 | Live viewer closes the tab | The camera keeps streaming for about 26 s (the WebRTC timeout). | Low | Send "stop watching" on `pagehide` |
| 15 | Cameras pile up | Every device that ever connected stays (10 "Camera" cards in the test site), default name "Camera", online ones not sorted first. | Medium (usability) | Pairing (see 4); ask for a name; owner can remove; sort online first |
| 16 | Times and days in the viewer | Uses the browser's timezone, not the home's. | Low | Use the site's `tz` |
| 17 | Small UI points | Home lists a site as a bare bold name; "Waiting to send: 0 pieces, 14.1 MB" counts the open period's bytes but not its pieces; "avc1.640c1f" shown to users; cards without a still have uneven heights; a still that fails to decode shows a broken image. | Low | Wording and layout |

### What held

- Owner actions (delete a period, remove a camera, settings) are refused without the password, on the LAN and from outside.
- A piece whose bytes don't match its hash is rejected and logged; a camera can't file pieces under another camera's id.
- Unknown or broken messages are ignored, and the session keeps working.
- The session cookie is HttpOnly, Secure and SameSite=Strict; Enter submits the login.
- Two live viewers at once work; when one leaves, the other keeps playing.
- The agent link to the server comes back within seconds after a server restart.

### Not run yet

Permission denied or no camera (A6); long agent outage with a full outbox (A7); camera names: empty, long, unicode, HTML (A8); settings changed while recording (A11); camera clock wrong (A12); switching camera while live (B4); a period across midnight (B5); playback with missing pieces after retention (B9, C4); many periods in a day (B10); wrong agent token and two agents for one site (C2); several cameras and viewers at once (C6). And everything that needs real devices: phones, Safari, Firefox, a real public server, IPv6, carrier NAT.

## Round 2: after the fixes (2026-12-10)

Same setup (test server, agent with `AGENT_HTTPS`, headless Chrome with a fake camera playing kitchen footage). Every finding above was fixed; this is how each was checked.

| # | Fix | Checked |
|---|---|---|
| 1 | The camera sends an open record, then chunks as they are made; the closed record carries `clip_end`, and stores drop chunks past it. A page that dies leaves its open period in `localStorage`, and the next start closes it where its chunks end. Stop and a self-stop close it at once. | Reload mid-period: the period closed at 30 s with all 17 chunks. Stop mid-period: closed, no leftover. Store test for `clip_end`. |
| 2 | Track `ended`, plus a watchdog (no frame for 15 s), stop the camera and say why. | Track stopped from the page: "stopped: the camera sent no video for 15 s" after 16 s, camera released. |
| 3 | The viewer reconnects with backoff (at most 10 s apart on the home network) and says "connection lost" or "the home's agent is not answering". Live video with no frame for 8 s stops and says so. | Camera killed during live: flagged after 9 s. Agent down 25 s: noticed in 7 s, reconnected by itself. |
| 4 | Each browser has a P-256 key (private half not extractable, in IndexedDB); the camera id comes from it, and the agent checks a signature on every connection. With an owner, new cameras wait for approval. A newer session replaces an older one. One camera tab per browser (Web Locks). | Keyless Hello refused (hostile script). New camera waited, then connected seconds after Approve. Second tab: "this browser already runs a camera in another tab". |
| 5 | Periods split at 10 minutes. | Unit test (the grouper). |
| 6 | Size caps per kind before a piece is accepted; a frame must match its announced size. | Flood: refused at Hello; agent memory flat at 20 MB. |
| 7 | The LAN address is read for every session. | Code only (no DHCP change in the test). |
| 8 | The wake lock is taken again when the page shows. | Code only (headless). |
| 9 | Frames come from `MediaStreamTrackProcessor` where the browser has it (Chrome, Edge), else a timer. | Processor in use in Chrome. Still needs a real phone. |
| 10 | `homecamd agent password`; `AGENT_HTTPS` serves the whole app with a self-signed certificate; the agent's discovery names its own home. | Camera on `https://agent:3096/camera`: found the home, connected after approval. |
| 11 | Start is disabled while starting. | Double click: one session. |
| 12 | Stop resets the status and disconnects the uploader. | Status blank after Stop. |
| 13 | 5 wrong passwords per address, then a growing wait (up to 15 min), on the server and on the agent. | 6th try: 429 "wait 1 s", even with the right password; right password after the wait: 200. |
| 14 | "Stop watching" on `pagehide`. | Camera stopped streaming 0.5 s after the viewer closed (was 26 s). |
| 15 | A name is required ("Where is this camera?"); online cameras first; owner can approve, remove, or remove from settings; the list refreshes every 20 s. | Removed camera disappears and is cut off at once ("the owner removed this camera"). |
| 16 | Times and days in the home's timezone (the agent uses its own if no server set one). | Browser in Tokyo, home in São Paulo: 11:59:01 shown, as recorded. |
| 17 | Home wording, file counts, no codec strings, even cards with a placeholder, a broken picture falls back to it. | Seen in the pages above. |
| also | Clips across a recording segment boundary had timestamps that jumped back (28 s of video played as 10 s). Parts are now joined end to start. | Replayed the 10:14 visit: 300 frames, 590.1 to 620.0 s, one timeline. |

### New in round 2, fixed

- A viewer on the home network stopped retrying when the agent went down: it fell back to the server, which asked for a login. It now keeps retrying the agent and offers the login.
- The owner's login on the home network lasted one connection; a reload asked again. It is now a 30-day session token kept by the browser (a new password ends them).
- Removing a camera left its session connected and uploading.
- A camera waiting for approval flipped back to "looking for the home's agent", and its "waiting to send" count didn't update.

### Known limits

- A removed or never-approved camera keeps asking (every 5 s) and shows up again as waiting. There is no "block".
- After Stop, the closing record of a period waits on the device until the next start; until then viewers see that period as "cut short".
- Not run in either round: permission denied (A6), long outage with a full outbox (A7), odd camera names (A8), settings changed while recording (A11), wrong camera clock (A12), switching camera while live (B4), a period across midnight (B5), playback with missing pieces (B9, C4), many periods in a day (B10), wrong agent token and two agents for one site (C2), load (C6), and everything on real devices.

## Round 3: full regression with our server (2026-12-13)

The first run of [QA-SPECS.md](QA-SPECS.md), after the kitchen linked to `https://api.oldphonehomecam.com`. Code at 885c6aa, then the fixes below. Envs: AUTO, PAIR (test server and agent, headless Chrome with kitchen footage), HOME (the kitchen), SRV (our server, seen from outside), EMU (the Android app). Started from the owner's report: past periods seen from outside loaded forever.

### Found and fixed in this round

| # | Case | What happened | Severity | Fix |
|---|---|---|---|---|
| 1 | E7, D2 | With video kept at home only, the agent never told the server about the video pieces, so a past period (or a day recap's video) watched from outside loaded forever. | High: the main outside feature | The agent lists that video on the server as entries without bytes (as for video kept on a camera); watching pulls it from the agent through the server, which keeps nothing (9a0eb95). The kitchen's 2,921 video pieces were offered again; the server was deployed. |
| 2 | G4 | The camera page wiped the reason Start failed (another tab, the agent refusing, …): the preview reopened and cleared the line. Start looked dead. | Medium | The preview clears only its own "no camera" line (5225083) |
| 3 | F9 | On the agent's own page with the agent down, a network error was retried up to 30 s apart with the browser's words ("Failed to fetch"). The delay also grew without a cap and overflowed after about 3 minutes down, after which it retried without pause. | Medium | Every error on the agent's page: "the home's agent is not answering: trying again", at most 10 s apart, the delay capped (5225083) |
| 4 | J1 | A leftover failed unit (`homecam-finalize.timer`, removed on 2026-12-12) | Low | `systemctl --user reset-failed` |

### Open findings

| # | Case | What happens | Severity | Suggestion |
|---|---|---|---|---|
| 5 | C13 | Delete removes a period everywhere with one click and no undo; Remove camera asks for a second click. | Medium | The same "click again to delete" |
| 6 | E11 | Right after an agent restart, Health outside shows the cameras offline for up to a minute (the report goes out before the cameras reconnect). | Low | Send Health again when a camera connects |
| 7 | E11 | The retired "Kitchen (before Dec 12)" keeps Health at "1 thing to check" forever. | Low | A camera that only holds history (or one the owner marks retired) is not a thing to check |
| 8 | E11 | The server's disk line says "video since Wed 9 Dec" while it keeps no video (only the listings). | Low | Say "listings since", or count only stored video |
| 9 | E7 | (Code reading) Video the agent's disk floor has already removed is still listed on the server; watching it waits 30 s for "the piece did not arrive". | Low | The agent answers a Want it cannot serve, and passes floor deletes on as listings removed |
| 10 | E6 | (Code reading) Video first listed as kept at home is not copied when the owner later ticks Server: the server already has the entry. Same for video kept on a camera. | Low | On a keep change, let the server ask for the bytes of listed entries |
| 11 | H2 | The Android status shows the error of the last address tried only (e.g. the typed wrong address), not that it tries several. | Low | "not connected to the home (tried 2 addresses)" |
| 12 | A3 | The app is 332 KB with brotli (the README said about 250 KB). | Low | README updated |
| 13 | E4 | The home router (192.168.1.1) cached the old answer for the server's name for hours, so the kitchen couldn't link. Worked around with a hosts file for the agent only (drop-in, to remove once the cache expires). A home whose router caches like this waits hours after a DNS change. | Ops | Nothing in the product; keep the server's address stable |

### Results

| Case | Result |
|---|---|
| A1 check.sh | pass (also after the fixes) |
| A2 eval | pass: 27/29 visits (the same two known misses), 10/10 empty windows clean, all light-change clips quiet, the cat among light steps found |
| A3 web build | pass, 332 KB brotli (see 12) |
| A4 APK | pass (Rust core and Gradle) |
| A5 deploy | pass (twice) |
| B1 camera connected | pass |
| B2 pre-roll, post-roll | pass: 10–11.5 s before, 5.5–7 s after (one 7 s pre-roll right after a camera start); no period left open |
| B3 stills | pass: 60 s apart |
| B4 agent restart | pass: camera back in 10 s, outbox empty |
| B5 resources | pass: ffmpeg 11% of a core, 250 MB |
| B6, G5 outbox after an outage | pass: agent down 60 s, chunks 8 → 29 delivered after |
| C1–C3 agent, index, floor | pass: 300 sampled files all present, every period has a picture, 174 GB free |
| C4 days limit | unit test (`each_store_keeps_what_the_setting_says`) |
| C6 approval | pass |
| C7 remove camera | pass: cut off at once ("the owner removed this camera") |
| C8 LAN owner login | pass: wrong refused, right works, survives a reload |
| C10, C11, I2, I3 hostile client | pass: keyless Hello refused; bad hash, 500 MB, other camera: no Want; garbage ignored |
| C13 delete everywhere | pass: gone on agent and server (see 5) |
| D1 recaps | pass: every finished day of both cameras |
| D2 recap outside | pass after fix 1: picture and video play from outside |
| D3 rebuilds | unit tests (`only_new_footage_rebuilds`, `a_rebuilt_recap_replaces_the_older`) |
| E1 HTTPS | pass: Let's Encrypt, until 2027-03-13 |
| E2 login, cookie | pass: wrong 401; HttpOnly, Secure, SameSite=Strict, 30 days |
| E3 rate limit | pass on PAIR: 429 on the 6th wrong try, the right password waits too |
| E4 agent link | pass (after the hosts workaround, see 13); "all sent" |
| E5 wrong agent token | pass: 401 after 0.8 s |
| E6 forwarding follows Video kept | pass: home only, no video bytes on the server; Server ticked, video copied |
| E7 past period outside, home only | **failed, fixed (1)**: plays from the kitchen at 1280×720 (a 96 s period fully loaded in 35 s, playing from the first seconds); the server keeps nothing; with the agent down, "this video is kept at home (or on the camera), and the home's agent is offline" |
| E8 server copy, agent down | pass |
| E9 kept on the camera only | pass: plays through agent and server |
| E10 live outside | pass: 1280×720 |
| E11 Health outside | pass (see 6–8) |
| E12 server restart | pass: agent linked again at once, the owner's session kept |
| E13 agent offline | pass: home and cameras shown offline |
| E14 owner actions outside | pass: Video kept, approve, delete, remove |
| E15, H3 join through the server | pass on the emulator: joined, approved, sends to the home's LAN address |
| E16 other sites on the VPS | pass: as before |
| E17 deploy | pass |
| F1–F4 viewer | pass on SRV and HOME |
| F6 save | pass: a 24 s H.264 MP4 |
| F7 live | pass on SRV and HOME (the stop timing was not measured this round) |
| F8 camera gone during live | pass: "live stopped: no video from the camera for 8 s" |
| F9 link lost | **failed, fixed (3)**: back 1 s after the agent returns |
| F11 Video kept panel | pass |
| F12 old camera | pass: Dec 11 plays on SRV and HOME |
| F13 phone size | pass: 412 px wide, no sideways scroll |
| G1 browser camera | pass |
| G4 second tab | **failed, fixed (2)** |
| G6 double Start | pass: one session |
| H1–H4 Android | pass: joined through the server (agent up and down), recorded away, delivered after |
| H5 screen off, Doze | pass: 41 pieces in 75 s |
| H6 on battery | pass: "saving power (720p, 10 fps)" |
| I1 actions without login | pass (LAN and server) |
| I4 secrets | pass: mode 600, no token in either log, the server's store owned by `homecam` |
| J1 units | pass after 4 |
| J2 old viewer | pass |
| J3 prune | pass: nothing older than 30 days |
| J4, J5 server unit, disk | pass: as `homecam`, 0 restarts, 61 GB free |

Not run this round: C9 (the agent's login limit; the server's passed), C12, F5, F10 (quality and keep override; rename passed), F14, G2 (inconclusive in headless Chrome; passed in round 2), G3, D4, I5; and DEV: G7, H7 (the owner's phone with `https://api.oldphonehomecam.com`).

### Fixed after round 3 (2026-12-13)

| # | Fix | Checked |
|---|---|---|
| 5 | Delete asks for a second click ("Click again to delete", in red, for 5 s), like Remove camera. | One click: nothing deleted, back to "Delete" after 5 s. Two clicks: deleted. |
| 6 | The agent sends Health again whenever a camera comes or goes. | Agent restarted with a camera open: Health outside "all good, Desk online" after 12 s. |
| 7 | A camera can be marked Retired in its settings: it keeps its recordings, Health shows it as "retired" and no longer counts it while offline. | Offline camera: "1 thing to check"; after Retired: "all good". |
| 8 | "video since" counts only video the store holds (a server that only lists the home's video shows none). | Unit test (held entries). |

## Round 4: the Android app on a real phone, priority 1 (2026-12-14)

The H cases of [QA-SPECS.md](QA-SPECS.md) marked Pri 1, on PHONE (a Pixel, Android 17, over USB
with adb) joined to HOME as "Phone". Code at 7e017d0. Every phone setting a case changed was put
back (rotation, permissions, battery, Doze, standby bucket, Wi-Fi). Removing "Phone" (H15) kept
its videos; it was approved again after.

### Findings, most severe first

| # | Case | What happens | Severity | Fix direction |
|---|---|---|---|---|
| 1 | H25 | Another app (the Camera app) takes the camera: homecam records nothing for as long as it holds it (75 s, no picture), while its notification and screen keep saying "Camera on · Records a video when something moves." It comes back by itself after. | High: a silent blind camera | Watch CameraX's camera state (closed / in use by another app); say "Another app is using the camera. homecam comes back when it's free." in the notification and status; tell the agent so Health shows it |
| 2 | H21 | Notifications refused twice: Start never starts the camera. The permission answer calls Start again, which asks again, which Android refuses at once: a loop restarting the preview (~7000 CameraX log lines in 10 s, 150% CPU, 7% normally). It also asks twice in a row after the first refusal. | High: the camera can't start, and the phone heats | Ask for notifications once (remember the refusal); start without them, with the "Notifications are off" notice |
| 3 | H49 | The app is updated while on: the camera stays off, the notification goes, and the screen shows the plain off state (the reason lived in the killed process). Only the owner's "offline" tells. Play installs updates at night, when cameras run. | High | Keep why it stopped on disk; after an update post a notification "homecam stopped for an update. Tap to start it again." (Android refuses a camera started from the background) |
| 4 | H42 | (Code) The phone looks for the home on the Wi-Fi only before it joined. A joined phone keeps the saved address; after the home computer's address changes it stays on "Can't reach the home computer". | High on a laptop or DHCP | While it can't reach the saved address, look on the Wi-Fi for the same home (site id in the announcement) and use the new address |
| 5 | H50 | (Code) After the phone restarts nothing starts the camera, and nothing says it's off. Android 14+ refuses a camera service started at boot. | Medium, needs a decision | At boot, a notification "homecam is off. Tap to start the camera." |
| 6 | H15 | The owner removes a recording phone: the phone reconnects at once and asks to join again ("Waiting for the owner to approve…"); the watch page shows "Phone wants to join" right after "Phone was removed". The phone is never told, and records into itself indefinitely. | Medium | The agent remembers removed camera ids (until the owner approves one again); the phone shows "The owner removed this camera from <home>." and stops |
| 7 | H2 | During the 10 s search after Start, the screen still says "The camera is off. This phone isn't recording." | Low | Hide the off notice while starting |
| 8 | H51 | The notification sits folded at the bottom of the shade, under chat apps; Stop shows only after Expand. | Low | Fine for Android; check the channel importance keeps it in the main section |
| 9 | H40 | (Code) Past the 2 GiB cap the oldest video is dropped without a word; the screen shows only "Waiting to send N MB". | Low | Say when old video was dropped |

### Results

| Case | Result |
|---|---|
| H1, H8 Found on the Wi-Fi, approved | pass (earlier the same day): "Found Home on this Wi-Fi (192.168.1.194)." in seconds; online with a picture ~9 s after Approve |
| H2 Agent down at Start | pass: records into itself after 10 s ("Can't reach the home computer…"); back 6 s after the agent; both pictures taken meanwhile arrived |
| H5 Screen off, Doze | pass: unplugged, screen off, forced deep idle for 10 min: 10 of 10 pictures |
| H15 Owner removes it | fail (finding 6); approved again: online, its 3 videos listed again |
| H20 Camera taken away while on | pass (after 7e017d0): no crash loop; "The camera stopped by itself. Android stopped it…" |
| H21 Notifications refused | fail (finding 2) |
| H23 Movement | pass: the owner waving made a video with a picture; all 420 frames decode |
| H24 Turning | pass: four turns with no movement opened no recording; standing picture 1080×1440. Turned upright 1.5 min into a 285 s video: the video stayed 1440×1080 (151 pieces, 4530 frames, no decode error); pictures upright from the first one after it ended; no recording opened when the turn reached the frames |
| H25 Another app takes the camera | fail (finding 1) |
| H36 Restricted bucket | pass: "Let it run in the background" put it on the battery allowlist (bucket exempted), so Android can't restrict it; pictures kept coming |
| H39 Wi-Fi drops 2 min | pass: "Can't reach…" within 20 s; back 9 s after; the 3 pictures (2 taken offline) arrived |
| H41 Agent restarts | pass: back in 11 s |
| H46 Swiped from recents | pass: same process, notification stays, pictures continue |
| H48 Killed | pass: `am kill` can't (foreground service); after `am crash` Android restarted it in 1.4 s and it reconnected |
| H49 Updated while on | fail (finding 3) |
| H51 Stop from the notification | pass: stopped in under 4 s; agent saw it go; "The camera is off." |
| H56 Live view | pass: live in ~8 s at 1080×1440; "Someone is watching live." on the phone, gone within 5 s of leaving |
| H40 Outbox fills | not run (hours offline); code: 2 GiB cap, oldest first, and the disk floor |
| H42 Address changes, H50 Phone restarts | fail by code reading (findings 4, 5) |
| H37 All night | pass, shortened to 1 h 10 min (2026-12-15, 18:34–19:44 UTC; the phone was needed back): one process throughout; 1,242 pieces with no gap over the 60 s still interval, even across five agent restarts (it recorded on and sent later); battery peaked at 40.9 °C while charging 77→100% and held at 40.7 °C full, thermal status moderate, below the app's "hot" (severe); app memory 123–131 MB, steady. Not seen: a whole night |

### Fixed after round 4

| # | Fix | Checked on the phone |
|---|---|---|
| 1 | The service watches the camera's state: closed for 3 s, the status and notification say "Camera paused · Another app is using the camera." with a notice; when it opens again the detector starts over after 1.5 s (as for a turn). | Camera app opened: "Camera paused · Another app is using the camera."; closed: "Camera on" again, pictures continue. (The phone faced a screen playing video, so whether a reopen still opens a recording wasn't measurable.) |
| 2 | Notifications are asked once; refused, Start starts without them. | Refused: the camera started at once with "Notifications are off for homecam."; no prompt loop; "Allow notifications" opens Android's page for them. |
| 3, 5 | Why it stopped is kept on disk ("on" with no camera running is Android having stopped it). After an update or a restart while on, a notification "Camera off · <name> / homecam was updated. Tap to start the camera again."; the tap starts it. | Updated while on, three times: the notification and "It stopped when homecam was updated."; one tap: recording and connected again. The restart notification shares the code; the phone was not rebooted. |
| 4 | Joined and unable to reach the home for 20 s, the service looks on the Wi-Fi for the same home (site id in the announcement) and adds that address to the ones the camera tries (the core now takes new addresses while running). | Not shown: it needs the home computer's address to change. |
| 6 | "the owner removed this camera" stops the camera (phone and browser) with its words; a person starting it again asks to join again. | Removed while recording: stopped, "The owner removed this camera from the home…"; Start: waits for approval; approved: online. |

New, low: with the phone at an angle where the screen doesn't turn (flat, or leaning far back), the
frames follow the screen, not the phone, so the picture can come out sideways.

### Round 5: the Android app, priority 2 (2026-12-15)

Same phone and home as round 4, over adb. Results:

| # | Result | What happened |
|---|---|---|
| H6 | pass | Unplugged: 600×800 instead of 1440×1080; "On battery: it records at lower quality." / "Plug it in for full quality."; Details "Battery 63%, lower quality to save power". |
| H33 | pass | 15%: "The battery is low (15%)." / "Plug it in: the camera stops when the battery runs out." |
| H34 | pass | Severe heat: "This phone is hot." / "It records at lower quality to cool down. Move it out of the sun or away from heat."; gone after the heat ended. |
| H35 | pass | Battery Saver on for 75 s: still on, pictures kept coming. |
| H58 | pass | The home's status line: "2 things to check · Phone's battery is low (15%) and 1 more", then "Phone is hot and 1 more". |
| H29 | pass | Medium/10 fps saved: the next pictures 600×800. High/15 fps saved while a video recorded: it kept 600×800 to its end (0 decode errors); the next opened at 1440×1080, 15 fps. |
| H47 | fail, fixed | After Force stop the app said "It stopped when the phone restarted." and posted "The phone restarted. Tap to start…": Android sends "booted" to a force-stopped app when it's next opened. Now the boot count tells them apart: a Force stop is a plain stop ("The camera is off.", no notification); checked. The home saw it offline at once. |
| H52 | pass | Start tapped twice: one service, one connection. Stop then Start: one disconnect, one connection. |
| H19 | pass | Refused twice: "homecam can't use the camera" with Open settings, which opens homecam's page in Android's settings. |
| H18 | pass, with a fix | "Only this time": recording went on with the app left (Android keeps it while the camera runs); after Stop and 90 s away Android took it back and Start asked again. But the off screen said "homecam can't use the camera" (the refusal from H19 was never forgotten). Now a camera allowed since clears it; checked: once "Only this time" ran out, "homecam needs the camera" with Allow the camera, which asks. |
| H22 | pass | Off the battery allowlist: "Android may stop the camera to save battery." with "Let it run in the background", which shows Android's question. Deny: the notice stays, nothing asks again. Allow: the notice goes. |
| H57 | pass | A standing phone's video (1080×1440, 142 s) plays whole with bars on the sides; the card pictures are cropped, not stretched. |

Found along the way:

- **Sideways video with auto-rotate off (high):** what was recorded followed the screen, and with
  auto-rotate off (this phone's setting) the screen never turns: a phone placed on its side
  recorded a sideways video. Now it follows the phone's motion sensor (a side counts after 2 s);
  lying flat (no side is up), the screen. Checked: flat follows the screen (tall when upright,
  wide with the screen turned). A bump left the sensor on a side after the phone lay flat again,
  and one video came out wide; flat now counts as no side. Not checked: the phone stood on its
  side (needs hands). For what the sensor can't tell (a phone lying flat), the owner can fix it:
  camera settings, "Picture", "Fixed: on its left side" and the like. Checked: "on its right side"
  turned the pictures and the next video a quarter clockwise within a minute; "Turns with the
  camera" turned them back.
- **A video's record could say the wrong shape (medium):** three videos said 1080×1440 while two
  of them are 1440×1080, because a new encoder during the video changed the record, and the turn
  check read a status a second old. The record keeps the shape the video opened with (test
  added), and the turn asks the core at that moment.
- A video cut by an update (the app killed mid-video) stays without an end on disk; the home
  shows it right ("2 minutes 10 seconds of movement"), it plays to its last piece.

Not run: H3, H4, H9, H12 (a phone that never joined: clearing this one would drop its camera
id, and there is no emulator image here), H10 (a firewall change), H7 and H14 (the owner password
on the server), H26 and H38 (by hand), H32 (15 minutes of
movement in view), H43 (it sends over mobile data). H37 (a long run) ran later the same day,
shortened (see above).

## Round 6: December 2026 redesign, five languages & full automated PAIR regression (2026-12-27)

Ran against the expanded [QA-SPECS.md](QA-SPECS.md) (A–Q) at commit `334e7f4` (with `oldphonehomecam_server`
at `c9ae0cc`). Envs: AUTO (all Rust workspace, server, and web tests + i18n parity validation),
PAIR (throwaway local `homecamd-agent` + `homecamd-server` + headless Chrome with fake camera +
hostile WebSocket client), and read-only SRV (`https://api.oldphonehomecam.com`).

### Found and fixed before/during this round

| # | Case | What happened | Severity | Fix |
|---|---|---|---|---|
| 1 | L3, L4 | Changing language in Settings inside the Android app only reloaded the WebView (`localStorage`) without updating native Android tabs/Camera/notifications; Android 13+ per-app locale didn't sync back to WebView; Android 8–12 lacked `AppLocalesMetadataHolderService`. | High | Added two-way `AndroidHomecam` bridge (`appLanguage`, `systemLanguage`, `setLanguage` via `AppCompatDelegate`), declared `AppLocalesMetadataHolderService` (`autoStoreLocales=true`), matched primary tags (`"pt"`), and preserved active tab in `onSaveInstanceState` (`9914d02`). |
| 2 | L6 | Segmented choice buttons (`.seg`, `minmax(5.5rem, 1fr)`) overflowed horizontally in longer languages (e.g. German `Automatisch` on a 412 px phone). | Medium | Widened `.seg` columns to `minmax(min(7.25rem, 100%), 1fr)` with `min-width: 0; overflow-wrap: break-word; hyphens: auto;` (`334e7f4`, deployed live). |
| 3 | L5 | `gb()` hardcoded `,` as thousands separator even when `size_gb` used `,` as decimal separator (`1,234,5 GB`); `mb()` hardcoded `.`; `watch_put_away` and `day_new` lacked singular/plural variants; `camera.rs` trimmed translated `camera_refused` instead of the wire prefix. | Medium | Added `decimal_sep` / `thousands_sep`, split `watch_put_away_*` and `day_new_*`, fixed wire prefix strip in `camera.rs`, and completed two-pass native proofreading across all 5 languages (`823b4b3`). |
| 4 | N1–N3 | `crates/homecamd/tests/computers.rs` (and `encrypted.rs`) put test stores in `std::env::temp_dir()` (`/tmp`). On hosts where `/tmp` is a tmpfs with < 20 GB free, the 20 GB disk floor pruned freshly synced test periods mid-test and failed `a_spare_computer_joins_takes_over_and_gives_back`. | Low | Added `test_base_dir()` in `computers.rs` and `encrypted.rs` to check `disk_space` > `default_floor` before using `temp_dir()`, falling back to `target/` otherwise. |

### Results

| Case | Env | Result |
|---|---|---|
| A1 Rust & web tests | AUTO | pass: `oldphonehomecam` workspace 119/119 (incl. `computers`, `encrypted`, `ffmpeg`, `about`, `synthetic`, `store`, `proto`, `see`, `camcore`), `oldphonehomecam_server` 95/95 (`happy_path`, `recap_email`, `recap_video`), `web` 9/9 + strict `clippy -D warnings` on `wasm32-unknown-unknown` |
| A3 web build | AUTO | pass: `web/dist` rebuilt cleanly (917 KB brotli with all 5 language tables) |
| K1, K2 LAN `/setup` & unprotected warning | PAIR | pass: `no_owner=true` before setup; short password rejected (400); valid setup sets `no_owner=false` |
| C6, C8, G1, G4, G6, H13 LAN browser camera & approval | PAIR | pass: HTTPS `/camera` waits for approval; XSS name `<b>QA</b> 📷` rendered literally with 0 alerts; 2nd tab blocked by Web Locks; UI owner login survives reload; `Add it` connects camera; Stop resets cleanly |
| I1, I3, C11 Security & hostile WS client | PAIR | pass: re-running `/setup` returns 403; garbage JSON & keyless camera Hello refused |
| E2, E3, E4, E5 Server login, rate limit & agent link | PAIR | pass: wrong password 401; valid login sets `HttpOnly` + `SameSite=Strict`; 6th wrong login returns 429; wrong agent token refused; valid agent links cleanly |
| K6, P6 Clock, GDPR export, logout others, password change | PAIR | pass: `PUT /api/me/clock` persists; `/api/me/export` returns valid JSON; `logout-others` ends 2nd session; password change ends other sessions & accepts new password |
| P7 Stripe webhooks | PAIR | pass: forged signature (400) & >5 min stale signature (400) rejected; valid signed event accepted (200) & deduplicated (200) |
| L1, L2, L3-bridge, L5, L6, K9 Five-language i18n & mobile layout | AUTO, PAIR | pass: 0 parity/XML errors across 1,082 web + 171 Android keys × 5 langs; all 5 languages switch cleanly in headless Chrome on real server; 0 horizontal scroll or `.seg` overflow at 360 px & 412 px across all 5 langs; WebView calls `AndroidHomecam.setLanguage("pt")` |
| P4, P5 Read-only grace & Play compliance | PAIR | pass: Web shows `"Your plan ended"`; simulated Android WebView (`AndroidHomecam`) shows `"This account is paused"` with plan strings hidden |
| N1–N3 Multi-computer failover | AUTO | pass (`a_spare_computer_joins_takes_over_and_gives_back`, 6.9 s with `TMPDIR` > 20 GB) |
| E1, Q2 Live server smoke & zero-downtime deploy | SRV | pass: `20261227-204456-c9ae0cc-334e7f4` switched in 18 s with 0 server restart; `https://api.oldphonehomecam.com` serves HTTPS, `owner=false` unauth, all 5 languages, bridge & `.seg` CSS fix |

Not run this round (needs real hardware / JDK / external accounts): A4 Android APK build (no JDK installed here), L3/L4 on physical Android 8–12 & 13–17 phones (`adb`), M1–M4 physical Wi-Fi/ONVIF camera, O1–O3 live speaker/mic voice check, Q1 Safari/Firefox/Edge/iOS, Q4 Windows & Raspberry Pi.
