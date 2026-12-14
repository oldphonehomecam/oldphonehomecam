The cases every regression runs are in [QA-SPECS.md](QA-SPECS.md); this file keeps the results of each round.

# QA round 1 (2026-12-10)

Exploratory testing in headless Chrome against a test server and agent on the laptop, with a fake camera playing real kitchen footage, plus a scripted hostile LAN client. The kitchen recorder and its store were not touched. Plan: 28 cases in camera, viewer and agent/server groups; the ones run are below, the rest are listed at the end.

## Findings, most severe first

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

## What held

- Owner actions (delete a period, remove a camera, settings) are refused without the password, on the LAN and from outside.
- A piece whose bytes don't match its hash is rejected and logged; a camera can't file pieces under another camera's id.
- Unknown or broken messages are ignored, and the session keeps working.
- The session cookie is HttpOnly, Secure and SameSite=Strict; Enter submits the login.
- Two live viewers at once work; when one leaves, the other keeps playing.
- The agent link to the server comes back within seconds after a server restart.

## Not run yet

Permission denied or no camera (A6); long agent outage with a full outbox (A7); camera names: empty, long, unicode, HTML (A8); settings changed while recording (A11); camera clock wrong (A12); switching camera while live (B4); a period across midnight (B5); playback with missing pieces after retention (B9, C4); many periods in a day (B10); wrong agent token and two agents for one site (C2); several cameras and viewers at once (C6). And everything that needs real devices: phones, Safari, Firefox, a real public server, IPv6, carrier NAT.

# Round 2: after the fixes (2026-12-10)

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

## New in round 2, fixed

- A viewer on the home network stopped retrying when the agent went down: it fell back to the server, which asked for a login. It now keeps retrying the agent and offers the login.
- The owner's login on the home network lasted one connection; a reload asked again. It is now a 30-day session token kept by the browser (a new password ends them).
- Removing a camera left its session connected and uploading.
- A camera waiting for approval flipped back to "looking for the home's agent", and its "waiting to send" count didn't update.

## Known limits

- A removed or never-approved camera keeps asking (every 5 s) and shows up again as waiting. There is no "block".
- After Stop, the closing record of a period waits on the device until the next start; until then viewers see that period as "cut short".
- Not run in either round: permission denied (A6), long outage with a full outbox (A7), odd camera names (A8), settings changed while recording (A11), wrong camera clock (A12), switching camera while live (B4), a period across midnight (B5), playback with missing pieces (B9, C4), many periods in a day (B10), wrong agent token and two agents for one site (C2), load (C6), and everything on real devices.

# Round 3: full regression with our server (2026-12-13)

The first run of [QA-SPECS.md](QA-SPECS.md), after the kitchen linked to `https://api.oldphonehomecam.com`. Code at 885c6aa, then the fixes below. Envs: AUTO, PAIR (test server and agent, headless Chrome with kitchen footage), HOME (the kitchen), SRV (our server, seen from outside), EMU (the Android app). Started from the owner's report: past periods seen from outside loaded forever.

## Found and fixed in this round

| # | Case | What happened | Severity | Fix |
|---|---|---|---|---|
| 1 | E7, D2 | With video kept at home only, the agent never told the server about the video pieces, so a past period (or a day recap's video) watched from outside loaded forever. | High: the main outside feature | The agent lists that video on the server as entries without bytes (as for video kept on a camera); watching pulls it from the agent through the server, which keeps nothing (9a0eb95). The kitchen's 2,921 video pieces were offered again; the server was deployed. |
| 2 | G4 | The camera page wiped the reason Start failed (another tab, the agent refusing, …): the preview reopened and cleared the line. Start looked dead. | Medium | The preview clears only its own "no camera" line (5225083) |
| 3 | F9 | On the agent's own page with the agent down, a network error was retried up to 30 s apart with the browser's words ("Failed to fetch"). The delay also grew without a cap and overflowed after about 3 minutes down, after which it retried without pause. | Medium | Every error on the agent's page: "the home's agent is not answering: trying again", at most 10 s apart, the delay capped (5225083) |
| 4 | J1 | A leftover failed unit (`homecam-finalize.timer`, removed on 2026-12-12) | Low | `systemctl --user reset-failed` |

## Open findings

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
| 13 | E4 | The home router (192.168.1.1) cached the old `*.example.com` answer for hours, so the kitchen couldn't link. Worked around with a hosts file for the agent only (drop-in, to remove once the cache expires). A home whose router caches like this waits hours after a DNS change. | Ops | Nothing in the product; keep the server's address stable |

## Results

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

## Fixed after round 3 (2026-12-13)

| # | Fix | Checked |
|---|---|---|
| 5 | Delete asks for a second click ("Click again to delete", in red, for 5 s), like Remove camera. | One click: nothing deleted, back to "Delete" after 5 s. Two clicks: deleted. |
| 6 | The agent sends Health again whenever a camera comes or goes. | Agent restarted with a camera open: Health outside "all good, Desk online" after 12 s. |
| 7 | A camera can be marked Retired in its settings: it keeps its recordings, Health shows it as "retired" and no longer counts it while offline. | Offline camera: "1 thing to check"; after Retired: "all good". |
| 8 | "video since" counts only video the store holds (a server that only lists the home's video shows none). | Unit test (held entries). |

