# Home overview (`/watch`, before a camera is opened): UX spec

Descriptive spec of the screen as it is on 2026-12-13. It says what the screen does and what is
not known. It does not judge or propose; the redesign step does that.

## Evidence Base

- **Evidence given:** code in `web/src/watch/` (`mod.rs`, `health.rs`, `settings.rs`, `cam.rs` CamCard only, `time.rs`), `web/style.css`, `web/src/main.rs`, `web/src/client.rs`, `crates/proto/src/lib.rs`, the server and agent answers (`crates/homecamd/src/cloud/mod.rs`, `home/agent.rs`, `home/lan.rs`); docs `ARCHITECTURE.md`, `README.md`, `QA-SPECS.md`, `QA.md`, `ROADMAP.md`; 5 baseline screenshots (`scratchpad/design/shots/baseline/home-*.png`, cited as **[B:name]**).
- **Extra states taken for this spec** on the test home (cited as **[X:name]**, copies in `evidence/`): LAN view open and LAN owner login (wrong, right, reload on a phone), dark mode, Video kept with nothing ticked, Video kept saved, agent stopped (outside view and LAN view), a camera renamed. Every change was put back (Video kept restored to "at home and on the server", Garage renamed back, agent restarted; Desk reconnected).
- **Observed vs. code-only:** observed: logged in through the server, LAN viewer, LAN owner, agent offline (both views), storage validation and save, light and dark, desktop 1280 and phone 390. Code-only: zero homes, zero cameras / all cameras waiting, health query failing, "connecting…", server errors other than login, approve and remove (not clicked: they change the test home for good), disk full, link to server down, low battery, hot camera.
- **User research:** none exists. No interviews, recordings, tickets or analytics. Every claim about people below is tagged; most are `Inferred` or `Unknown`. The only behaviour evidence is the owner's own QA notes (`docs/QA.md`).
- **Coders:** no subagents; the designer read the code directly (one evidence source, so no ownership ledger was needed beyond this thread).

---

## 1. Feature Overview

The home overview is the first thing `/watch` shows once the page is connected: the home's name,
how the home is doing, the owner's jobs (new cameras, where video is kept), and one card per
camera. It is the hub of the watch page: every camera view starts from a card here, and the back
gesture returns here.

- **Entry point:** `/watch` loads and its connection loop succeeds (`web/src/watch/mod.rs:186-201`). From outside, after the owner logs in (login form: separate spec, `03-login`). On the home network, at once, with no login.
- **Scope:** the "Watch" title and connection line, the logged-out form as a placeholder, the LAN "Owner" fold, and per home: name, Health panel, "New cameras want to join" box, "Video kept" panel, camera cards, the "No cameras yet" note.
- **Exit point:** a click on a camera card (`cam.rs:35-37`) opens the camera view (`02-camview`). Other exits: the "homecam" link in the top bar (`main.rs:236`) and the "At home" links inside Health (`health.rs:107-109`).
- **Object level:** page level (connection, owner state), home level (Health, Video kept, Pending box: one per home), camera level (cards, pending rows). Nothing is selectable in bulk.

Through the human lens: it is a **status board with a front door**. The top tells you whether you
are connected and how, a folded line tells you whether anything needs a look, and the cards are
the doors into each camera. Through the engineering lens: one reactive list of homes
(`sites: RwSignal<Vec<SiteInfo>>`, `mod.rs:80`), re-read every 20 s, rendered by a keyed `<For>`
whose key decides when a home's whole section is rebuilt (see §8).

## 2. Feature Context (IA)

```
/            start page: "Home found on this network" -> "Watch its cameras" (/watch?site=…),
             "Use this device as a camera" (/camera?site=…), "Owner: watch from anywhere" (/watch)
/camera      this device as a camera
/watch       ── Home overview  (this spec)
             │    ├─ logged-out form (outside only)          -> 03-login
             │    ├─ Owner fold (home network, not owner)    -> LAN owner login, inline
             │    └─ per home: Health · New cameras · Video kept · camera cards
             └── #camera  Camera view (one camera)            -> 02-camview
```

- Routes: `main.rs:238-242`. The top bar holds one link, "homecam", to `/` (`main.rs:236`).
- The camera view is not a route: opening a card pushes `#camera` onto history and hides the overview with `display: none` (`mod.rs:103-107, 117`); the browser's back (or the phone's back gesture) fires `popstate`, which clears the selection (`mod.rs:111`). The overview stays mounted while hidden, so its folds and form state survive a round trip.
- The start page links to `/watch?site=<id>` (`main.rs:62`). `/watch` never reads `site` (searched `watch/mod.rs`, `health.rs`, `settings.rs`, `cam.rs`: no `util::param`). On the agent there is only one home, so the parameter changes nothing; on the server, every home of the owner is listed whatever the URL says.
- The installed app starts at `/` (`web/manifest.webmanifest`, `start_url`), so the overview is always one link away from the app's first screen.
- Analogous screens: the start page (`main.rs:52-69`) is the other "list of homes" (found on the network, with two actions each); the camera view's "Camera settings" fold (`settings.rs:69-90`) is the other owner form, and reuses `places_boxes`. Differences: the start page lists homes as text rows with links; the overview lists cameras as picture cards. Camera settings asks for a second click before Remove (`settings.rs:29-36`); the pending box's Remove does not (`settings.rs:210`). Classification of these differences: `Unknown` (no source says whether they are deliberate).

## 3. User Journey

No research exists; the "think" column is the designer's inference throughout.

**A. Owner, outside the home, on a phone (the main case in the brief).**

| Step | Sees | Thinks (Inferred) | Does | Response |
|---|---|---|---|---|
| 1 | Their browser or the installed app at `/` | "I want to see the house" | Taps "Owner: watch from anywhere" (or a bookmark to `/watch`) | `/watch` loads; `/api/me` says not owner |
| 2 | "Watch", a password field, a code field, "Log in" [B:login-desktop is the same page] | "Log in first" | Types the password, taps "Log in" | `/api/login`; on success the connection loop restarts (`mod.rs:119`) |
| 3 | "through the server", the home name, "Health: 1 thing to check", the new-camera box, "Video kept: …", cards [B:home-mobile] | "Is everything OK? Which camera?" | Reads the Health line, maybe opens it | Health opens, reloads (`health.rs:85`) |
| 4 | Cards with the latest picture, a green dot or "· offline" | "Kitchen, let me look" | Taps a card | Camera view (exit) |

Behind the login cookie (30 days, `QA.md` round 3 E2), later visits skip step 2.

**B. Family member at home, on the home Wi-Fi (not the owner).**

| Step | Sees | Thinks (Inferred) | Does | Response |
|---|---|---|---|---|
| 1 | Start page: "Home found on this network: Test home" | "That's us" | Taps "Watch its cameras" | `/watch?site=…`, connects at once |
| 2 | "on the home network (from the agent)", "Owner" fold, home name, "Health: …", cards [B:home-lan-desktop] | `Unknown` what "Owner" or "agent" mean to them | Taps a card | Camera view (exit) |

**C. Owner at home.** As B, then opens "Owner", types the password, "Log in": the fold disappears and the new-camera box and "Video kept" appear in place [X:lan-owner]. The session is kept 30 days in this browser (`home/lan.rs:310`, `mod.rs:268`), so later visits open straight into the owner view [X:lan-owner-reload-mobile, observed on a phone after a reload].

## 4. User Context

| Row | Content | Provenance | Source |
|---|---|---|---|
| Roles | Owner (one password per home), anyone on the home network (watch only), cameras (not viewers) | System fact | `ARCHITECTURE.md` Roles; `home/lan.rs:1-4, 288` |
| Persona 1: the owner | Set the system up; approves cameras, picks where video goes, checks health; watches from outside on a phone | Role: system fact. Technical comfort: Inferred (they installed an agent on a home computer) | BRIEF; `ARCHITECTURE.md` "The big picture" |
| Persona 2: a family member | Watches at home on the Wi-Fi; no password; non-technical | Inferred (BRIEF says "non-technical members too") | BRIEF only |
| Frequency | Unknown. No analytics. The page re-reads the list every 20 s, which suggests it is left open for a while: Inferred | Unknown | `mod.rs:203-209` |
| Device | "mostly on a phone" | Inferred (stated in the brief, not measured) | BRIEF |
| Goal (user) | Know the home is safe / see what happened | Inferred | none |
| Goal (feature) | Show the home's state and route to a camera; host owner jobs | System fact (what it renders) | `mod.rs:143-164` |
| Goal (interaction) | One tap to a camera; one glance at Health | Inferred | placement |
| Prior knowledge | Knows the camera names (they named them: `QA.md` round 2 #15, "Where is this camera?"). Words "agent", "server", "periods", "stills": Unknown whether family members know them | Mixed: names Evidenced (the app asks for one); vocabulary Unknown | `QA.md` |
| Mental model | "A list of my cameras, tap to watch" for the family: Inferred. The owner's model of "agent" vs "server" vs "home": Inferred from the docs they wrote | Inferred | — |
| Environment | Phone, outside or at home; often a quick check | Inferred | — |
| State on arrival | No filters, no selection, no remembered fold state (all folds start closed, `health.rs:85`, `settings.rs:141`); a LAN owner token may be in `localStorage` (`mod.rs:248`) | System fact | code |

Personas contrasted: the owner sees everything and can act; the family member sees the same
health and cameras but none of the owner panels, and a bare "Owner" fold.

## 5. Screen Context

Frame: a top bar with "homecam" (`main.rs:236`), then `main` at most 64rem wide, centred, 1rem
padding (`style.css:5`), 0.6rem under 40rem (`style.css:67`). System font, line height 1.4,
light and dark follow the system (`index.html` `color-scheme`, no custom dark colours in
`style.css`) [X:srv-dark-open].

Vertical order (always top to bottom, one column):

1. `h1` "Watch" (`mod.rs:115`).
2. Connection line: muted mode text plus a red error span on the same line (`mod.rs:116`).
3. Logged-out form (outside, not logged in) (`mod.rs:118-120`).
4. "Owner" fold (home network, not owner) (`mod.rs:121-125`).
5. Per home, a `section` (`mod.rs:148-162`): `h2` home name, Health fold, new-camera box (owner, if any waiting), Video kept fold (owner), card grid, "No cameras yet" note.

Measured placement [B:home-desktop, B:home-mobile]: on desktop with everything folded, the cards
start about 380 px from the top; on a 390 px phone about 395 px, then one card per row at full
width. With Health and Video kept open, the phone's first card starts about 1,120 px down
[B:home-open-mobile].

## 6. Feature Anatomy

| # | Part | What it shows | Source |
|---|---|---|---|
| 1 | Title | "Watch" | `mod.rs:115` |
| 2 | Connection line | Mode: "through the server" or "on the home network (from the agent)"; error span: "connecting…", "connection lost: reconnecting…", "the home's agent is not answering: trying again", "<error> (trying again)" | `mod.rs:69, 116, 189, 213, 219, 230` |
| 3 | Logged-out form | Password, "code (if 2FA is on)", "Log in", error span | `mod.rs:286-295` (03-login) |
| 4 | Owner fold | Summary "Owner"; inside, password and "Log in" (no code field on the LAN) | `mod.rs:121-125, 289-291` |
| 5 | Home name | `h2` with `SiteInfo.name` | `mod.rs:149` |
| 6 | Health fold | Summary "Health" / "Health: all good" / "Health: 1 thing to check" / "Health: N things to check"; inside: problem list (orange), a table (Agent, Server, Home disk, At home, Server disk), a camera table (Camera, Now, Last movement, Last picture), "Measured <ago>." | `health.rs:84-127` |
| 7 | New cameras box | Bold "New cameras want to join" + "(only approve ones you just set up)"; one row per waiting camera: name, " · online now" if connected, "Approve" (accent), "Remove" (small, muted); an error span | `settings.rs:198-218` |
| 8 | Video kept fold | Summary "Video kept: <places in words>"; inside: "Where (a camera can choose otherwise)" with 2–3 checkboxes; "How long (days, 0 = until the disk is nearly full)" with camera / home / server days and "most on a camera (GB)"; "Save" and a note; a footer note | `settings.rs:140-154` |
| 9 | Camera card | A `button`: the newest still of the last 24 h (16:9, cropped) or a black box "no picture yet"; a dot (green if online, grey if not), the name, " · offline" | `cam.rs:21-42, 481-486`; `style.css:22-25, 33-35` |
| 10 | Empty note | "No cameras yet: open this app on a phone or laptop at home and choose "Use this device as a camera"." | `mod.rs:159-161` |

## 7. Interaction Flow

**Connect (page level).** `Watch` starts the loop (`mod.rs:98-99`). `connect()` reads `/api/me`
(`mod.rs:62`): `lan: true` (the agent's page) connects without login; otherwise `owner: true` is
needed, else the error `"login"` (`mod.rs:65-67`). On success: owner state is set (`is_owner`,
`mod.rs:241-254`: the server's Welcome says `owner: true`; on the LAN a stored token is resumed),
mode text set, error cleared, the client stored, the list read (`mod.rs:196-201`).

**Keep up.** While connected the loop wakes every 1 s and re-reads the list every 20th second
(`mod.rs:203-210`). The list is sorted per home: online cameras first, then by name, ignoring
case (`mod.rs:90`).

**Lose and retry.** Connection closed: mode cleared, "connection lost: reconnecting…"
(`mod.rs:211-214`), then the loop connects again. Branches on failure (`mod.rs:218-233`):
- the page was once on the home network: "the home's agent is not answering: trying again", retry after 2 s doubling to 10 s; if the answer was `"login"`, the login form shows as well;
- `"login"` on the server's page: the form shows, the loop stops until the form succeeds (`mod.rs:119`);
- anything else: "<error> (trying again)", retry after 2 s doubling to 30 s.

**Health.** Loaded when the panel is created and again on every open or close (`toggle`
fires for both, `health.rs:83, 85`). A failed query changes nothing (`health.rs:78`).

**New camera.** "Approve" sends `ApproveCamera`, "Remove" sends `RemoveCamera` (no second click)
(`settings.rs:186-196`). Success re-reads the list; the camera's `pending` flag changes, which
changes the home's key, so the section is rebuilt: the row leaves the box, an approved camera
becomes a card. Failure writes the reply in the box's error span.

**Video kept.** Ticking or typing changes local signals only; the summary follows the ticks at
once, before saving [X:storage-none]. "Save" (`settings.rs:116-139`): no place ticked → "tick at
least one place" and nothing is sent; else `SetKeep` with the four numbers (`camera_gb` at least
1). Success: note "saved", list re-read; the home's `keep` is part of the key, so the section is
rebuilt and the panel closes [X:storage-saved-300ms: closed 300 ms after Save, summary already
new; the "saved" note was not seen].

**LAN owner login.** The Owner fold's form sends `Login` on the open connection
(`mod.rs:264-272`); the token goes to `localStorage` under `hc_owner:<site>`; owner set to true;
the fold disappears and the owner panels appear (`mod.rs:121, 151-152`).

**Open a camera (exit).** Card click → `open` → `#camera` pushed, selection set, window scrolled
to the top (`mod.rs:103-107`).

## 8. State Specification

### 8.1 Page connection (one per page)

| State | Shown | Entered by | Leaves by |
|---|---|---|---|
| Connecting | Title; error span "connecting…" (red) | page load; Login success (`mod.rs:189`) | connect ok / fail |
| Needs login (outside) | Title, empty mode, login form; no homes | `/api/me` not owner, page never on LAN (`mod.rs:224-228`) | form success → Connecting |
| Connected, viewer (LAN) | "on the home network (from the agent)", Owner fold, homes without owner panels [B:home-lan-desktop] | connect ok, no valid token | Owner login; connection lost |
| Connected, owner | "through the server" or the LAN line; owner panels [B:home-desktop, X:lan-owner] | connect ok + owner | connection lost |
| Lost | mode cleared; "connection lost: reconnecting…" | `closed` while connected (`mod.rs:204, 211-214`) | next connect attempt |
| Retrying (LAN) | "the home's agent is not answering: trying again"; **the last list stays on screen unchanged** [X:off-lan-mobile-3s: Desk still with a green dot, "Health: 1 thing to check"] | connect fails, page was once LAN | agent back (seen 2 s after restart in this run; `QA.md` r3 #3: 1 s) |
| Retrying (server) | "<error> (trying again)" | other connect error | connect ok |

Terminal: none; the loop runs until the page is left (generation counter, `mod.rs:176-187`).
Owner state is sticky inside a connection: there is no log-out control on the page (searched
`web/src`: no "logout"/"Log out"). On the LAN an expired token is dropped silently and the Owner
fold returns (`mod.rs:249-252`).

### 8.2 Home section (one per home)

Rebuilt from scratch whenever its key changes: home id + each camera's id, online, pending and
`settings.keep` + the home's `keep` (`mod.rs:126-129`). Not in the key: camera names, the
`server` flag, the home's name, `seen`, other settings. Rebuilding closes every fold in the
section, discards unsaved Video kept edits, reloads Health and re-fetches card pictures (from the
in-page cache, `mod.rs:46-56`). A rename is therefore not shown on the card until something in
the key changes or the page reloads [observed: card still "Garage" 25 s after "saved" for
"Garage X"].

| State | Condition | Shown |
|---|---|---|
| No homes | `Sites` returns `[]` (server owner without homes) | Nothing under the connection line (code-only) |
| No cameras / all waiting | every camera `pending`, including none (`mod.rs:146`) | Empty grid + "No cameras yet…" note; for the owner the new-camera box too, so both show at once (code-only) |
| Cameras | at least one approved camera | grid of cards, online first |
| Waiting cameras, owner | ≥1 `pending` and owner | new-camera box between Health and Video kept |
| Waiting cameras, not owner | ≥1 `pending`, LAN viewer | nothing in the overview; only Health's camera table lists them as "waiting for approval" [X:lan-owner-wrong] |
| Agent offline (outside) | server not linked to the agent | cards all "· offline" (server forces `online=false`, `cloud/mod.rs:507-511`); Health "3 things to check" with "The home's agent is offline (last heard now)." [X:off-srv-health] |

### 8.3 Health fold

`Unloaded` ("Health") → `Loaded` (summary from `problems().len()`) on the first answer. Closed by
default; open/close each reload it. While it stays open nothing reloads it on a timer
(`health.rs` has no timer; observed: open for 50 s, unchanged, "Measured now."), except a rebuild
of the section. A failed query leaves "Health" with no count and nothing inside (code-only).

### 8.4 New cameras box

`Hidden` (not owner, or none waiting) → `Listed` → (click) `Sending` (no visible change, buttons
stay active) → `Done` (row gone after the rebuild) or `Error` (reply text in the box's span,
row stays). Code-only beyond `Listed`.

### 8.5 Video kept fold

`Closed` (summary = saved places) → `Open, unchanged` → `Edited` (summary already shows the
edited places, e.g. "Video kept: nowhere" [X:storage-none]) → `Save`:
`Invalid` ("tick at least one place", muted grey, panel stays open) | `Sending` (no indicator) →
`Saved` (rebuild: panel closed, summary = new places) | `Error` (reply in the note, panel open).
Closing the fold with unsaved edits keeps them until a rebuild or a reload (code: signals live in
the component).

### 8.6 Camera card

`Loading` and `No picture` look the same: the black box "no picture yet" shows until the still
arrives (`cam.rs:22, 38`; `picture()` starts from `None`). `Picture` once loaded. A picture that
fails to decode falls back to the black box (`cam.rs:483`). The picture is fetched once per
section build, from stills of the last 24 h only (`cam.rs:28`): a camera whose newest still is
older shows "no picture yet". `Online` (green dot, name only) / `Offline` (grey dot, name +
" · offline"). A retired camera is a normal offline card (CamCard has no retired case;
Health shows "retired", `health.rs:51-52`).

## 9. Business Rules

Written as conditionals. "UX rule" = what the screen does; "cause" = the rule behind it.

1. IF the page is served by the agent (`/api/me` `lan: true`) THEN watching needs no login. Cause: anyone on the home network may watch; changes need the owner password (`home/lan.rs:1-4`, `ARCHITECTURE.md`).
2. IF the page is served by the server AND the visitor is not the logged-in owner THEN only the login form shows (`mod.rs:65-67, 224-228`). Cause: outside viewing is owner-only (`home/lan.rs:3-4`, `QA-SPECS` E1).
3. IF a camera is `pending` THEN it gets no card; IF the viewer is the owner it gets a row in the new-camera box (`mod.rs:154`, `settings.rs:184, 198`). Cause: with an owner, new cameras wait for approval (`ROADMAP.md:65`).
4. IF every camera of a home is pending (or there are none) THEN the "No cameras yet" note shows (`mod.rs:146, 159`).
5. Cards are ordered online first, then by name, case ignored (`mod.rs:90`). Cause: `QA.md` round 1 #15, "online ones not sorted first".
6. Health counts a problem (`health.rs:11-43`) IF: the agent is offline; a disk's free space is under its floor ("full: the oldest video is being deleted") or under floor + 5% of the disk ("almost full"); the agent is online but not linked to its server; more than 500 pieces wait to be sent; a camera that is not pending, and is online or not retired, is offline, or has a battery under 20% and not charging, or is hot. Only the first matching camera condition counts (offline, else low battery, else hot).
7. IF the home has no server THEN the "on the server" box and the "server" days field are not shown, and "on the server" is never named in the summary (`settings.rs:101, 147, 166`). Footer note changes: with a server "Pictures and the list of periods always go to the home and the server; this is about the video."; without "This home has no server: video stays on the cameras or at home." (`settings.rs:152`).
8. IF no place is ticked (server ignored when the home has none) THEN Save is refused in the browser (`settings.rs:125-127`, `proto Places::somewhere`).
9. A day count of 0 means no day limit: video goes only when the disk nears its floor (legend, `settings.rs:144`; `proto Keep` doc). "most on a camera (GB)" is saved as at least 1 (`settings.rs:123`).
10. Outside, IF the agent is not linked THEN every camera is shown offline (`cloud/mod.rs:507-511, 526-528`) and every owner action answers "this home's agent is offline" (`cloud/mod.rs:660-663`); Health is the agent's last report with `agent_online` false (`cloud/mod.rs:521-529`).
11. The server's Health adds its own disk ("Server disk"); the agent's does not (`agent.rs:156`, `cloud/mod.rs:529`).
12. A LAN owner session lasts 30 days (`home/lan.rs:310`); login is limited to 5 wrong tries per address, then a growing wait (`QA.md` round 2 #13).

## 10. Permission Rules

| Part | Outside, logged out | Outside, owner | Home network, viewer | Home network, owner |
|---|---|---|---|---|
| Title, connection line | shown | shown | shown | shown |
| Login form | shown | hidden | hidden | hidden |
| Owner fold | hidden | hidden | shown | hidden |
| Health | hidden | shown (with Server disk) | shown | shown |
| New cameras box | hidden | shown if any | **hidden** | shown if any |
| Video kept | hidden | shown | **hidden** | shown |
| Camera cards | hidden | shown | shown | shown |

Everything is hidden, nothing is disabled. Rationale in code: owner panels render only when
`owner` is true (`mod.rs:151-152`); the agent would refuse anyway ("the owner password is needed
for this", `home/lan.rs:288`), so hiding avoids offering an action that fails. Whether the hiding
of waiting cameras from family members is deliberate: `Unknown`.

## 11. Validation Rules

| Input | Purpose | Required | Default | Validation |
|---|---|---|---|---|
| Owner password (LAN fold) | Become owner in this browser | not marked | empty | None in the browser; agent answers "wrong password" after 0.8 s for a wrong password, for the rate limit, and when the home has no owner set (`home/lan.rs:296-307`) |
| Where: on the camera / at home (the agent) / on the server | Places for the home's video | at least one | home + server (`proto Places::default`) | "tick at least one place" (`settings.rs:126`) |
| camera / home / server days | Day limits | no | 0 | `type=number min=0`; empty or not a number saves 0 (`settings.rs:115`). Below 0: the browser's own constraint message (native validation, no `novalidate`; code-only) |
| most on a camera (GB) | Cap inside a camera | no | 8 | `min=1`; 0 is blocked by the browser; empty saves 1 (`settings.rs:115, 123`; code-only) |
| Approve / Remove | Decide a waiting camera | — | — | none; one click each |

No upper limits on days or GB in the browser.

## 12. Error & Recovery

| Failure | Message (verbatim) | Carries | User still cannot tell |
|---|---|---|---|
| First connect, in progress | "connecting…" (red) | problem-ish | that it is not an error |
| Link dropped | "connection lost: reconnecting…" | problem, recovery (automatic) | how long; whether the list below is current |
| Agent down, LAN page | "the home's agent is not answering: trying again" | problem, recovery | that cards and Health below are the last known state (a green dot stays green) [X:off-lan-mobile-3s] |
| Other connect error, server page | "<browser or server error> (trying again)", e.g. "disconnected" | recovery; problem in raw words | cause |
| Agent offline, seen from outside | Health: "The home's agent is offline (last heard now)." and each camera "… is offline (last seen …)" [X:off-srv-health] | problem, partial cause | the rest of the table is the last report: "Server: linked, all sent" and "Measured now." show next to "Agent: offline" |
| Health query fails | nothing; summary stays "Health" | — | that Health failed |
| Approve / Remove fails | the reply, e.g. "this home's agent is offline", "disconnected" | problem | whether to retry; buttons look unchanged |
| Video kept, nothing ticked | "tick at least one place" (muted grey) | recovery | that it is an error (same style as hints) |
| Video kept save fails | the reply next to Save | problem | — |
| LAN owner login | "wrong password" (red) [X:lan-owner-wrong] | problem | whether it was the rate limit or a home without an owner |
| LAN owner token expired | none; the Owner fold returns | — | that they were logged out |

Irreversible actions on this screen: Remove on a waiting camera (one click; the camera can ask to
join again and shows up as waiting again, `QA.md` round 2 "Known limits"). Approve is reversible
only by removing the camera from its settings in the camera view. Video kept changes can delete
video: a lower day limit removes older video (`QA-SPECS` C4); Save does not warn.

## 13. Accessibility

- **Keyboard:** every control is native: `button` cards, `details/summary` folds, `input`, `button` (`cam.rs:37`, `health.rs:85`, `settings.rs:141`). Tab order follows the page order. Enter submits the login (`QA.md` round 1 "What held").
- **Screen readers:** a card's name is its text: "Desk" for an online camera (the green dot is an empty `<i>`, `cam.rs:39`), "no picture yet Garage · offline" for an offline one without a picture; the still has `alt=""` (`cam.rs:483`). Online state is carried by colour alone (green `#38a169`, 3.25:1 on white). No `aria-live` anywhere (searched `web/src`): connection changes, the "saved" note and errors are not announced. The password inputs have placeholders only, no labels (`mod.rs:288, 290`); Video kept inputs are wrapped in labels (`settings.rs:96, 145-148`). Health tables use `th` without `scope`.
- **Contrast (computed):** muted text `#777`: 4.48:1 on white, 4.18:1 on the dark page; accent `#2b6cb0` (the fold summaries, links): 5.42:1 on white, 3.46:1 on dark; errors `#c53030`: 3.43:1 on dark; problems `#c05621`: 4.57:1 on white. Dark mode uses the same colours (`style.css:1`) [X:srv-dark-open].
- **Touch:** "Approve" is 40 px tall, "Remove" 27 px (measured, desktop); checkboxes are the browser's default size.
- **Language:** `lang="en"`, page title always "homecam".

## 14. Responsive

One breakpoint, 40rem (`style.css:66-77`). For this screen it changes only the page padding (1 →
0.6rem) and Health's table text (0.9 → 0.8rem). The card grid (`minmax(12rem, 1fr)`,
`style.css:22`) fits one card per row at 390 px, so each card's picture grows to the full width
(about 366 × 206 px) [B:home-mobile]; on desktop the cards stay about 195 px wide and the rest of
the 64rem row is empty [B:home-desktop]. Health's tables wrap cells ("Home / disk", "Last /
movement") [B:home-open-mobile]. The Video kept number fields wrap onto several lines. No
interaction changes between sizes. Locale: English only, strings in code; dates "Sun 13 Dec
2026" in the home's timezone (`time.rs:310-315`); sizes in "GB" computed as GiB with one
decimal (`time.rs:306-308`); relative times "now", "5 min ago", "3 h ago", "2 days ago"
(`time.rs:286-294`). No RTL handling.

## 15. Microcopy

| Place | Text | Source |
|---|---|---|
| Title | "Watch" | `mod.rs:115` |
| Mode | "through the server" / "on the home network (from the agent)" | `mod.rs:69` |
| Owner fold | "Owner" | `mod.rs:122` |
| Health summary | "Health" / "Health: all good" / "Health: 1 thing to check" / "Health: N things to check" | `health.rs:86-92` |
| Health problems | "The home's agent is offline (last heard …)." · "The home disk is full: the oldest video is being deleted." · "The server disk is almost full (… free)." · "The agent cannot reach the server: recordings wait at home." · "N recordings still to send to the server." · "Garage is offline (last seen …, battery was N%)." · "Desk's battery is low (N%): plug it in." · "Desk is hot: recording at lower quality." | `health.rs:14-40` |
| Health rows | "Agent: running, started …" / "offline"; "Server: linked, N to send" / "linked, all sent" / "not linked, N waiting" / "none (home network only)"; "Home disk: X GB free of Y GB (keeps Z GB free) · video since <day>"; "At home: <URLs>"; "Server disk: …" | `health.rs:99-110, 64-67` |
| Camera table | "Camera / Now / Last movement / Last picture"; Now: "online", "offline", "retired", "waiting for approval" + " · battery N%, charging, hot, saving power"; "never" | `health.rs:46-62, 113-120` |
| Footer | "Measured …." | `health.rs:123` |
| New cameras | "New cameras want to join (only approve ones you just set up)"; "· online now"; "Approve"; "Remove" | `settings.rs:201-210` |
| Video kept | "Video kept: at home and on the server" (places joined with commas and "and"; "nowhere"); "Where (a camera can choose otherwise)"; "on the camera", "at home (the agent)", "on the server"; "How long (days, 0 = until the disk is nearly full)"; "camera", "home", "server", "most on a camera (GB)"; "Save"; "saved"; "tick at least one place" | `settings.rs:99-101, 141-174` |
| Cards | "no picture yet"; " · offline" | `cam.rs:38-39` |
| Empty | "No cameras yet: open this app on a phone or laptop at home and choose "Use this device as a camera"." (matches the start page's link text, `main.rs:63`) | `mod.rs:160` |

Words used for one thing: the home's machine is "the agent", "the home's agent", "at home (the
agent)", "home"; recorded material is "video", "recordings", "pictures", "the list of periods".

## 16. Analytics

None: no analytics, telemetry or beacon calls in `web/src` (searched). Nothing on this screen is
measured; the only behaviour record is the owner's QA notes.

## 17. Decisions Already Embodied

| Decision | Source |
|---|---|
| One watch page for the home network and outside; on the home network, watching needs no login, changes need the owner password | Confirmed, `ARCHITECTURE.md` Roles; `home/lan.rs:1-4` |
| Health folded under each home with a one-line summary ("all good" or a count) | Confirmed, `ROADMAP.md:79` |
| The agent reports Health to the server once a minute and when a camera comes or goes | Confirmed, `ROADMAP.md:79`; `QA.md` round 3, "Fixed after round 3" #6 |
| New cameras wait for the owner's approval on the watch page | Confirmed, `ROADMAP.md:65`; `QA.md` round 2 #4 |
| Online cameras first; the list refreshes every 20 s | Confirmed, `QA.md` round 2 #15 |
| A retired camera is not counted as a thing to check | Confirmed, `QA.md` round 3, "Fixed after round 3" #7 |
| A camera opens as its own screen; back returns to the list | Confirmed, code comment `mod.rs:101-102` |
| Video kept is set per home, a camera may override it | Confirmed, `ARCHITECTURE.md` (Where video is kept); legend `settings.rs:143` |
| "Remove" on a waiting camera takes one click, "Remove camera" in settings two | Unknown (QA round 3 #5 made Delete two clicks "like Remove camera"; the waiting row was not mentioned) |
| Owner panels sit above the camera cards | Unknown |
| Card picture = newest still of the last 24 h | Unknown |
| No log-out control | Unknown |

## 18. Observed Friction

Descriptive; no remedies. Evidence is code, a screenshot, or marked unverified.

```
F-001  Saving Video kept rebuilds the home section: the panel closes at once and the "saved" note is destroyed.
       -> The owner cannot see that the save worked except by reading the changed summary line.
       -> settings.rs:133-135 + mod.rs:126-129; X:storage-saved-300ms (closed at 300 ms, no note)
       -> Category: feedback.  Origin: presentation.

F-002  The Video kept summary follows unsaved ticks ("Video kept: nowhere" before Save).
       -> Nothing distinguishes the saved setting from an edit in progress; a closed panel with unsaved edits reads as the current setting.
       -> settings.rs:141; X:storage-none
       -> Category: comprehension, trust.  Origin: presentation.

F-003  "tick at least one place" uses the muted hint style, not the error colour, next to the Save button.
       -> The refusal looks like a hint; nothing says the save did not happen.
       -> settings.rs:126, 150 (class "note"); X:storage-none
       -> Category: feedback, error-handling.  Origin: presentation.

F-004  On the home network, while the agent is unreachable, the last list stays as it was: green dots, "Health: 1 thing to check".
       -> A viewer cannot tell which parts are live; a camera looks online while nothing is known.
       -> mod.rs:218-223 (sites not cleared); X:off-lan-mobile-3s
       -> Category: trust, feedback.  Origin: presentation.

F-005  Outside, with the agent offline, Health mixes the last report with the present: "Agent: offline" above "Server: linked, all sent", "last heard now", "Measured now.".
       -> The owner cannot tell how old the figures are or whether the link line is current.
       -> cloud/mod.rs:521-529; health.rs:99-105, 123; X:off-srv-health
       -> Category: trust, comprehension.  Origin: model.

F-006  Health loads when the section is built and on open/close only; the 20 s list refresh does not touch it unless the section's key changes.
       -> A summary such as "Health: all good" may be minutes old with no sign of its age until opened ("Measured …" is inside).
       -> health.rs:74-85; mod.rs:203-209; observed: open 50 s, unchanged
       -> Category: feedback, trust.  Origin: presentation.

F-007  Camera names are not in the section key: after a rename the card keeps the old name.
       -> The owner cannot confirm a rename from the overview until a reload or another change.
       -> mod.rs:126-129; observed "Garage" 25 s after "Garage X" was saved
       -> Category: consistency, feedback.  Origin: presentation.

F-008  A card shows "no picture yet" both while its still loads and when there is none in the last 24 h.
       -> Loading, an empty camera, and a camera whose pictures are older than a day look the same.
       -> cam.rs:22, 28, 38; picture() cam.rs:481-485 (code-only for the 24 h case)
       -> Category: comprehension.  Origin: presentation.

F-009  An online card says only the name with a green dot; an offline card adds "· offline".
       -> Online is signalled by colour alone (3.25:1 on white) and is absent from the accessible name.
       -> cam.rs:39; style.css:34-35; B:home-desktop
       -> Category: accessibility.  Origin: presentation.

F-010  Cameras waiting for approval are invisible to a viewer who is not the owner, except as rows in the folded Health table.
       -> A family member who just set up a camera cannot see from the overview that it waits for someone, or for whom.
       -> mod.rs:151, 154; X:lan-owner-wrong (Health table lists Hall and Porch "waiting for approval", no box)
       -> Category: discoverability, information-architecture.  Origin: model.

F-011  The LAN owner entry is a fold labelled "Owner"; nothing says what it unlocks. After login it vanishes; there is no log-out.
       -> A viewer cannot tell what "Owner" gives; an owner cannot tell they are logged in except by the new panels, or end the session.
       -> mod.rs:121-125; B:home-lan-desktop; X:lan-owner
       -> Category: discoverability, comprehension.  Origin: presentation.

F-012  A waiting camera is described by its name and " · online now" only; Approve and Remove act on one click, show no progress, and Remove is a small muted button next to a large accent Approve.
       -> The owner has little to tell a known device from a stranger's beyond the name; Remove gives no second chance, unlike "Remove camera" and "Delete".
       -> settings.rs:201-211; style.css:44 (27 px vs 40 px measured); QA.md round 3 #5
       -> Category: trust, consistency, interaction.  Origin: model (identity), presentation (buttons).

F-013  Owner panels (new cameras, Video kept) sit between the Health line and the camera cards.
       -> On a phone the first card starts about 395 px down with panels folded and about 1,120 px with them open; the cameras, the way into watching, come last.
       -> mod.rs:150-158; B:home-mobile, B:home-open-mobile
       -> Category: information-architecture, efficiency.  Origin: presentation.

F-014  The connection line names the transport: "through the server", "on the home network (from the agent)"; "connecting…" uses the error colour.
       -> The first words describe plumbing; a normal start looks like an error for a moment.
       -> mod.rs:69, 116, 189 (colour of "connecting…" code-only)
       -> Category: comprehension.  Origin: presentation.

F-015  Health uses system words and raw values: "Agent", "keeps 92.9 GB free", "At home: http://192.168.1.194:3096 https://127.0.0.1:3097"; an offline camera shows its last battery as "Now" ("offline · battery 100%, charging").
       -> A non-technical reader cannot tell which lines matter or whether a battery figure is current.
       -> health.rs:56-61, 99-110; B:home-open-desktop
       -> Category: comprehension, cognitive-load.  Origin: presentation.

F-016  The "No cameras yet" note shows whenever every camera is waiting, also above or below a box listing those cameras.
       -> The owner reads "No cameras yet" while two cameras ask to join.
       -> mod.rs:146, 159-161 (code-only)
       -> Category: comprehension.  Origin: presentation.

F-017  Video kept asks for three day limits and a GB cap where 0 has a special meaning, and the summary names places only.
       -> The owner cannot see the day limits without opening the panel; the meaning of "0" is only in the legend.
       -> settings.rs:141-149; B:home-open-desktop
       -> Category: cognitive-load.  Origin: model.

F-018  Errors and changes are not announced (no aria-live); muted text is 4.48:1 on white; accent links 3.46:1 and errors 3.43:1 on the dark page; "Remove" is 27 px tall.
       -> Screen-reader users miss reconnects and save results; low-vision users in dark mode get low-contrast fold summaries.
       -> searched web/src for aria-; style.css:1, 8, 21, 44; X:srv-dark-open
       -> Category: accessibility.  Origin: presentation.

F-019  Opening a camera scrolls to the top; returning shows the overview at whatever scroll the camera view had.
       -> After a round trip the owner may not land where they left the list.
       -> mod.rs:106, 117 (inferred, unverified)
       -> Category: navigation.  Origin: presentation.

F-020  "wrong password" on the LAN covers a wrong password, the rate limit, and a home with no owner set.
       -> After 5 tries the right password is refused with the same words.
       -> home/lan.rs:296-307, 276 (code-only)
       -> Category: error-handling.  Origin: model.
```

## 19. Open Questions

The user is away; each question carries the designer's recommended answer, taken for now.

1. **Who uses the overview on the home network without the password?** Recommended answer: family members, non-technical, mostly on phones (from the brief). Taken. Affects §4 persona 2.
2. **Does the owner usually have one home or several?** The server lists every home of the owner; the test home and the kitchen are one each. Recommended answer: one home today; several is a paid-plan future (`ARCHITECTURE.md`). Taken.
3. **Is the 24 h window for the card picture deliberate?** Unknown in code and docs. Recommended answer: no deliberate reason found; treat as a side effect of the query range (`cam.rs:28`). Taken as `Unknown` in §17.
4. **Is the rebuild on save (panel closes, note lost) known to the owner?** No doc mentions it. Recommended answer: not deliberate (the code writes "saved" right before the rebuild). Taken.
5. **What does the server show for a home whose agent has never linked?** Not observed; the server would answer with an empty Health (`unwrap_or_default`, `cloud/mod.rs:524`): "Home disk: 0.0 GB free of 0.0 GB", "Server: none (home network only)", no cameras. Recommended answer: investigate in the next round; not needed for this spec.
6. **How often does the owner open Health, and on which device?** No analytics. Recommended answer: Unknown; leave tags as `Unknown`.
7. **Does approving through the server while the agent is offline do anything?** Code says it answers "this home's agent is offline" (`cloud/mod.rs:660-663`); not clicked. Recommended answer: as the code says.

## 20. Assumptions

- The test home (Desk recording, Garage offline, Porch and Hall waiting, one home, with a server) is representative of the states that matter; disk full, low battery, hot and link-down were not produced.
- Headless Chrome at 1280 and 390 px stands for desktop and phone; no real phone or Safari was used.
- The brief's statements ("mostly on a phone", "non-technical members too") describe real users; they are not measured.
- Native constraint validation on the number inputs behaves as browsers do by default (not exercised).

## 21. UX Acceptance Criteria (current behaviour)

1. Given the server's `/watch`, logged out, when the page loads, then only "Watch" and the login form show, and no home is listed.
2. Given the server's `/watch` and the owner's cookie, when the page loads, then the line says "through the server" and each home shows its name, a "Health…" fold, the new-camera box if any camera waits, a "Video kept: …" fold, and cards.
3. Given the agent's `/watch` with no owner token, when it loads, then the line says "on the home network (from the agent)", an "Owner" fold shows, and neither the new-camera box nor "Video kept" shows.
4. Given the Owner fold, when a wrong password is submitted, then "wrong password" shows in red next to "Log in" after about a second.
5. Given the Owner fold, when the right password is submitted, then the fold disappears and the owner panels appear; after a reload in the same browser the owner panels show without logging in.
6. Given cameras with mixed states, when the list renders, then online cameras come first, then by name ignoring case, and waiting cameras have no card.
7. Given an online camera, then its card shows a green dot and its name only; given an offline camera, a grey dot and "<name> · offline".
8. Given a camera with no still in the last 24 h, then its card shows a black box "no picture yet".
9. Given Health with one problem, then the summary reads "Health: 1 thing to check"; opening it lists the problem in orange, the home table and the camera table, and "Measured …".
10. Given Video kept open, when every place is unticked, then the summary reads "Video kept: nowhere" before saving; when Save is clicked, "tick at least one place" shows and nothing is sent.
11. Given Video kept open with a valid change, when Save is clicked, then within a second the panel is closed and the summary names the new places.
12. Given a camera renamed in its settings, when the owner returns to the overview, then the card shows the old name until the page reloads or the home's key changes.
13. Given the agent's page and the agent stopped, when the page notices, then the line reads "the home's agent is not answering: trying again" in red and the cards and Health summary stay as last shown; when the agent is back, the line returns to the mode text within about 10 s.
14. Given the server's page and the agent stopped, when the list refreshes (within 20 s), then every card reads "· offline" and Health counts the agent offline plus each offline camera.
15. Given a card, when it is clicked, then the camera view opens, the URL gains `#camera`, and the browser's back returns to the overview with its folds as they were.
