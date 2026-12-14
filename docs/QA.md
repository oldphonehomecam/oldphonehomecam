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
