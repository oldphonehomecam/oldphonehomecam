# Camera view (`/watch#camera`): UX spec

Descriptive spec of the screen as it is on 2026-12-13 (restyled with the SYSTEM.md tokens, not yet
redesigned). It says what the screen does and what is not known. It does not judge or propose;
the redesign step does that.

## Evidence Base

- **Evidence given:** code `web/src/watch/cam.rs` (CamView, CamState, Recap, PeriodRow, picture), `settings.rs` (Settings, places_boxes, cam_ref), `time.rs`, `mod.rs` (camera_screen, reason, owner control), `web/src/player.rs`, `web/src/client.rs`, `web/src/util.rs`, `web/style.css`, `crates/proto/src/lib.rs` (Period, Piece, Camera, CameraSettings, Places); the agent and server answers to owner actions (`crates/homecamd/src/home/agent.rs`, `cloud/mod.rs`); docs `QA-SPECS.md` (F cases), `QA.md`, `ARCHITECTURE.md`, `README.md`, `docs/design/SYSTEM.md`.
- **Screenshots:** baseline from `shots.mjs camview` (light and dark, desktop 1280 and phone 390), cited **[B:name]**; extra states from scripts in the scratchpad (`design/camview-states.mjs`, `camview-garage.mjs`, `camview-owner.mjs`; full-size PNGs in `scratchpad/design/shots/02-camview-states/`), cited **[X:name]**. Small JPEG copies in `evidence/`: `top-desktop`, `top-mobile`, `scrolled-mobile`, `live-desktop`, `delete-armed-desktop`, `settings-desktop`, `tomorrow-desktop`, `garage-dark-desktop`. States cited without a copy (remove-armed, settings-own-places, lan-viewer, period-playing, garage light) were read from the scripts' output and the scratchpad PNGs, which a reboot may clear.
- **Observed vs. code-only:** observed: open (outside, owner), loaded day with recap, a closed period loading and playing, the open ("recording now") period playing, Live waiting and live, a period chosen while live, Save as MP4 (preparing, saved), Delete armed and its 5 s fallback, previous days and a future day (empty), Settings open, a no-change Save ("saved"), the "Video kept" boxes opened (not saved), Remove camera armed (not confirmed), back to the overview (focus, scroll), the offline camera Garage (Offline button, "cut short" period with no picture, playback from the store), phone top and scrolled (sticky player), home-network viewer (no owner), home-network "Owner log in" pressed inside the view, owner Log out from inside the view. Code-only: every error message (period load, Live "did not start", "connection was lost", Delete/Save/settings refused, Share refused), the list or recap failing to load, the empty-list flash before the first answer, a slow day change, the confirmed Delete and Remove, a rename's effect on the header, Share (headless desktop Chrome offers no share sheet), a settings value outside the form's options.
- **Nothing was changed for good on the test home:** one Settings Save with the values unchanged; Delete and Remove were armed and left; the "Video kept" boxes were opened and the page closed unsaved; one MP4 went to the scratchpad.
- **User research:** none exists. No interviews, recordings, tickets or analytics. Every claim about people is tagged; most are `Inferred` or `Unknown`. The only behaviour evidence is the owner's own QA notes (`docs/QA.md`).
- **Coders:** no subagents; the designer read the code directly (one evidence source, so the ownership ledger is this thread for every section).

---

## 1. Feature Overview

The camera view is the screen for one camera: a video player at the top that shows either live
video or one past period, a bar with **Live** and the day (‹ day · date · day ›), the day's recap
(a picture and a short video, with Save and Share), the day's periods as picture tiles, and, for
the owner, a folded "Camera settings" form at the very bottom.

- **Entry point:** a click on a camera card in the Home overview (`cam.rs:134-136`). `camera_screen.open` stores the overview's scroll position and the camera id, pushes `#camera` onto browser history, sets the selection and scrolls to the top (`mod.rs:418-423`). The overview stays mounted but hidden (`mod.rs:308`, `style:display` "none").
- **Scope:** header (`‹ Cameras`, camera name), the player, the status line under it, the bar (Live, ‹ day, the date, day ›), the recap block, the period tiles (play, Save, Delete), "Nothing recorded this day.", "Camera settings" (name, still interval, height, fps, before/after, where video is kept, Retired, Save, Remove camera).
- **Exit points:** `‹ Cameras`, the browser's back button or the phone's back gesture (all three go through `history.back()` → `popstate`, `mod.rs:424-438`); a confirmed **Remove camera** (`removed` runs `back` and reloads the list, `mod.rs:332-335`); the "homecam" link in the top bar. Closing the tab stops live (`cam.rs:346-357`).
- **Object level:** page level (the player and its one status line, shared by everything), day level (the period list and the recap follow the chosen day), period level (each tile: play, Save, Delete), camera level (settings, Remove). Nothing is selectable in bulk.

Through the human lens, the view is a **single stage with a contact sheet under it**: one screen
area where whatever you pick plays (live or past), and below it a grid of the day's moments to pick
from. One quiet grey line under the stage, the **whisper line**, carries every message the screen
has. Through the engineering lens: one `<video>` element driven through Media Source Extensions
by `CamState` (`cam.rs:393-413`), where an `epoch` counter makes "the newest request wins"
(`cam.rs:404-405, 450-451, 495`), and one `status` signal written by every action
(`cam.rs:327, 372`).

## 2. Feature Context (IA)

```
/            start page                                    (05-start)
/camera      this device as a camera                       (04-camera)
/watch       Home overview                                 (01-home)
  └── #camera  Camera view  (this spec), one camera of one home
        ├─ player + status line
        ├─ Live · ‹ day · date · day ›
        ├─ recap (picture, video, Save picture, Save video, Share)
        ├─ period tiles (play · Save · Delete)
        └─ Camera settings (owner)  -> Remove camera -> back to the overview
```

- **Not a route:** `#camera` is a history entry, not a page. The selected camera lives in a signal (`mod.rs:416`); a reload at `/watch#camera` shows the overview (nothing reads the hash: searched `watch/mod.rs`, `main.rs`). The camera view cannot be bookmarked or shared as a link to one camera or one day.
- **What it is given:** a snapshot of the home (`SiteInfo`) and of the camera (`Camera`) taken at the click (`mod.rs:336`, `cam.rs:323`). The overview's 20 s list refresh does not reach it: name, online state and settings stay as they were at the click.
- **Back:** `popstate` clears the selection, restores the overview's scroll position, focuses the card that was opened, and reloads the list "so a rename shows at once" (`mod.rs:427-438`). Observed: after `‹ Cameras`, hash empty, focus on the Desk card button [X: back].
- **Top bar** stays (the frame, `main.rs`): "homecam" link and the owner control. Its "Owner log in" panel lives inside the hidden overview (see §10, F-012).
- **Analogous parts elsewhere** (each difference classified `Unknown` unless a source says why):
  - The overview's pending-camera **Remove** (`cam.rs:211-287`): a Confirm stage with words ("Remove Porch? It can ask to join again."), Cancel, Escape, busy label "Removing…", errors as "⚠ Couldn't remove: … Try again.". The camera view's **Remove camera** is a label swap with no timeout, no Cancel, no busy label and the raw error (`settings.rs:29-47, 89`).
  - The overview's **Video kept** form (`settings.rs:354-459`): "Saving…", "✓ Saved." for 4 s, Cancel when changed, "Not saved" badge, field errors, blocked when offline. The camera's own settings form (`settings.rs:48-91`) has none of these: a "saved" word that stays, and raw errors.
  - The camera **card** in the overview shows an online dot and "Offline · seen 1 h ago" (`cam.rs:98-112`); the view's header shows only the name, and online state appears only as the Live button's label ("Live" / "Offline").
  - **Delete** (`cam.rs:729-741`) and **Remove camera** (`settings.rs:29-36`) are both "click twice"; Delete drops back after 5 s, Remove does not. QA.md finding 5 records that Delete was given the second click "like Remove camera".

## 3. User Journey

No research exists; the "thinks" column is the designer's inference throughout.

**A. Owner outside the home, on a phone: "did anything happen?"**

| Step | Sees | Thinks (Inferred) | Does | Response |
|---|---|---|---|---|
| 1 | Overview, the Desk card with its newest picture | "Let me look at the desk" | Taps the card | View opens scrolled to top; `#camera` pushed |
| 2 | `‹ Cameras`, "Desk", an empty black player with 0:00 controls, **Live**, ‹ day, "Sun 13 Dec 2026", day ›, the recap picture and its video [X: top-mobile] | `Unknown` whether the black player reads as "press play" or "nothing here" | Scrolls | The recap is a picture of up to 9 moments plus a 10 s video (ARCHITECTURE "Day recaps") |
| 3 | Rows: thumbnail, "22:52:40 · 7 s", Save, Delete; the player sticks at the top, up to 40% of the screen [X: scrolled-mobile] | "That one" | Taps a row | Status "loading 22:52:40…", then plays; status "Sun 13 Dec 2026 · 22:52:40"; the row gets a blue outline |
| 4 | The video plays inside the sticky player; the status line has scrolled away | `Unknown` | Taps another row, or Live | The newest choice replaces the old one (`epoch`) |
| 5 | | "Done" | Back gesture | Overview, same scroll place, focus on the card |

**B. Family member at home, on the home Wi-Fi (no owner login).** Same as A, without Delete and
without "Camera settings" [X: lan-viewer-desktop: 0 Delete buttons, no settings]. Save (MP4) and
Live are there. "Owner log in" in the top bar does nothing visible here (§10).

**C. Owner checking live.** Presses **Live**: the button fades (disabled), status "waiting for the
camera…", then "live" when the first piece plays [X: live-desktop]. There is no Stop. Live ends
when a period is picked, on back, on tab close, or by itself ("live stopped: …").

**D. Owner cleaning up.** Presses **Delete** on a tile: it turns red, "Click again to delete"
[X: delete-armed-desktop]; a second press within 5 s deletes (the tile disappears, nothing is
said); no second press, it goes back to "Delete" after 5 s (observed after 5.5 s).

**E. Owner changing a camera.** Scrolls past every period to "Camera settings" (blue, at the very
bottom [B: camview-desktop]), opens it, edits, **Save**; "saved" appears beside the button.

## 4. User Context

| Row | Content | Provenance | Source |
|---|---|---|---|
| Roles | Viewer (anyone on the home network, or the owner logged in through the server) and owner. Owner adds Delete and Camera settings | System fact | `cam.rs:386, 751`; ARCHITECTURE "Access" |
| Who | One family; the owner set it up; other members may not be technical | Evidenced (brief and README describe the intended users), behaviour `Unknown` | BRIEF.md, README |
| Device | Mostly phones; the owner also uses a desktop | Inferred | BRIEF.md says "mostly on a phone"; no analytics |
| Frequency | The owner opens it after something happened, or to check live; the family less often | Inferred | no data |
| Arrival state | Today's date, empty player, list newest first, recap of today if one exists, settings closed | System fact | `cam.rs:326, 371, 428, 669-671`; `<details>` closed by default |
| Main goal | "See what happened" (a period) or "see now" (Live) | Inferred | QA-SPECS F4, F7 name both as core |
| Feature goal | Pick one moment from a day and play, save or delete it | System fact (what it offers) | `cam.rs:742-755` |
| Prior knowledge | Phone video apps and other camera apps (timeline scrubbers, event lists) | Inferred | no research |
| Expected words | "event", "clip", "recording", "motion"; the UI says "period" nowhere visible, shows times and lengths | Words expected: `Unknown`; UI words: system fact | §15 |
| Mental model of a tile's "7 s" | The clip's length | Inferred | The number is the movement time; the clip adds about 10 s before and 5 s after (`proto/lib.rs:167-169`, ARCHITECTURE "Periods at full quality"); see F-005 |
| Mental model of Live | Pressing Live again stops it (QA-SPECS F7 says so) | Contested: the spec says it; the code disables the button while live | `QA-SPECS.md` F7, `cam.rs:374` |
| Environment | Outside: mobile data, the server passes video through from home (QA.md: a 96 s period fully loaded in 35 s) | Evidenced for one run | `QA.md` E7 result |
| Accessibility needs | `Unknown` | Unknown | no research |

## 5. Screen Context

- **Container:** `<section class="camview">` inside `main` (max width 64rem, side padding 16 px) (`cam.rs:366`, `style.css:70, 226`).
- **Desktop 1280 [X: top-desktop]:** header row (bordered `‹ Cameras` button, "Desk" in bold 18 px h2) at y≈87; player 992×558 with rounded corners, black; status line; bar; recap in two columns (picture left, video right, `grid auto-fit minmax(18rem,1fr)`); "Save picture" "Save video" small buttons; period tiles 4 per row (`minmax(14rem,1fr)`), each a bordered card with Save and Delete stacked under it, not inside it [X: delete-armed-desktop]; "Camera settings" as a blue summary line after the last tile, 81 tiles below the fold on the test day [B: camview-desktop, 5,997 px tall page].
- **Phone 390 [X: top-mobile, X: scrolled-mobile]:** same order. Under 40rem the player becomes `position: sticky; top: 0; max-height: 40vh` (`style.css:258`), and periods become one per row: a 7rem thumbnail, the time and length, then Save and Delete to the right (`style.css:259-264`). The status line and the bar scroll away under the sticky player.
- **Before anything plays,** the player is an empty black box with native controls at 0:00 (desktop height about 150 px because it has no video size yet; it grows to the video's shape once something plays) [B: camview-desktop vs X: live-desktop].
- **Dark mode** follows the tokens; the player and recap keep a black background [B-dark: camview-offline-desktop].

## 6. Feature Anatomy

| # | Part | What it is | Source |
|---|---|---|---|
| 1 | `‹ Cameras` | `button.plain.back`, bordered; runs `back` (history back) | `cam.rs:368` |
| 2 | Name | `<h2>` with the camera name at open time | `cam.rs:369` |
| 3 | Player | `<video class="player" controls playsinline muted>`; one for live and past | `cam.rs:371`, `style.css:227` |
| 4 | Status line | `<p class="note">`, grey, empty at open; every action writes it | `cam.rs:372`, `style.css:230` |
| 5 | Live | primary (blue) button; label "Live" if the camera was online at open, else "Offline"; disabled while live or offline | `cam.rs:374` |
| 6 | ‹ day / date / day › | two bordered buttons around a bold date "Sun 13 Dec 2026" | `cam.rs:375-377`, `time.rs:117-120` |
| 7 | Recap | a looping, muted, autoplaying video with the picture as poster; the picture as a link that opens it in a new tab | `cam.rs:673-676` |
| 8 | Recap buttons | "Save picture", "Save video", "Share" (only if the browser can share these files) | `cam.rs:677-687` |
| 9 | Period tile | one button: the period picture (or a grey box) and "HH:MM:SS · N s" (or "recording now" / "cut short"; plus " · close to the camera" for big movement) | `cam.rs:744-747` |
| 10 | Save | small button under the tile, only for closed periods | `cam.rs:748-750` |
| 11 | Delete | small button, owner only; first click "Click again to delete" in red | `cam.rs:751-753`, `style.css:87` |
| 12 | Empty day | "Nothing recorded this day." | `cam.rs:385` |
| 13 | Camera settings | `<details class="settings">` with a form, a note and Remove camera; owner only | `settings.rs:69-91` |

The movement boxes the period record carries (`Period.boxes`, `proto/lib.rs:178`) are not drawn
anywhere in the web app (searched `web/src` for `boxes`: only the "Video kept" checkboxes).

## 7. Interaction Flow

**Open.** Click card → `#camera` pushed, scroll to top (`mod.rs:418-423`) → CamView mounts: day =
today's midnight in the home's time zone (`cam.rs:326`, `time.rs:48-53`); periods query starts
(`cam.rs:344`); recap query starts (`cam.rs:630-666`); each tile, as it is made, fetches its
picture through the shared picture cache (`cam.rs:713-719`, `mod.rs:47-57`). Focus is not moved:
the clicked card is hidden, so focus falls to `<body>` (observed: `activeElement` = body).

**Play a period.** Click a tile → `play(p)` (`cam.rs:447-490`):
1. Stops live if on; marks the tile as playing (blue outline, `style.css:249`); bumps `epoch`.
2. Status "loading HH:MM:SS…" (`cam.rs:456`).
3. Asks for the period's pieces, sorts by `seq`; no pieces → "this period has no video" (`cam.rs:458-460`).
4. Fetches the first piece (init), works out the codec, opens the player; appends; then fetches and appends each chunk in order, checking after each that no newer request has started (`cam.rs:461-476`). After the first chunk it seeks to the start and plays (`cam.rs:473-475`, `player.rs:120-125`).
5. When all are in: status "Sun 13 Dec 2026 · 22:59:05" (the day and the movement start time); on error, the error text (`cam.rs:483-487`).
Playback starts as soon as the first chunk is in; the rest stream in behind it. Observed: status "loading 23:00:55…" at 250 ms with the video already moving; final status by 6 s.

**Live.** Click Live → `go_live()` (`cam.rs:494-571`): bumps `epoch`, clears the playing tile,
`live = true` (Live disabled), status "waiting for the camera…", asks the server/agent to watch
(`client.rs:164-173`). Pieces arrive as parts, are reassembled, queued (`cam.rs:510-524`). A loop
every 100 ms: on the first init piece opens the player and says "live"; appends the rest; keeps
playback a little behind the newest frame and only the last 30 s buffered (`player.rs:90-112`).
It stops itself when: the connection closed → "live stopped: the connection was lost"; no piece for
8 s after it started → "live stopped: no video from the camera for 8 s"; nothing within 20 s →
"the camera did not start live video" (`cam.rs:532-547`). Picking a period, back, or closing the
tab sends "stop watching" (`cam.rs:346-357, 437-444, 448`). Observed: "waiting for the camera…" at
300 ms, "live" by 7 s; picking a period then re-enabled Live and showed the period.

**Change day.** ‹ day: midnight of (day − 12 h); day ›: midnight of (day + 36 h) (`cam.rs:375-377`)
(half-day steps make daylight-saving days land on the right date). The date label changes at once;
the periods query and recap query run again (`cam.rs:417-435, 630-666`). The list is replaced only
when the answer arrives; the recap is cleared at once. There is no limit: day › goes past today
(observed "Mon 14 Dec 2026", "Nothing recorded this day." [X: tomorrow-desktop]). The player and the
status line are left as they were (observed: "saved desk-2026-12-13-23-00.mp4" still shown on
Sat 12 Dec and Mon 14 Dec; the Sun 13 period still in the player).

**Save a period (MP4).** Save → `save(p)` (`cam.rs:585-618`): status "preparing the file…"; fetches
every piece into memory; joins; rewrites times to start at 0:00 (`media::from_zero`); triggers a
download named `<camera>-<YYYY-MM-DD-HH-MM>.mp4` (`time.rs:61-64`, `util.rs:178-181`); status
"saved desk-2026-12-13-23-00.mp4" (observed). The in-memory file is released after 60 s.

**Save / Share recap.** "Save picture" / "Save video" trigger downloads named
`<camera>-<YYYY-MM-DD>-recap.jpg|mp4` (`time.rs:88-90`). "Share" opens the system share sheet with
both files; a cancel ("Abort") says nothing; other errors go to the status line (`cam.rs:680-686`).

**Delete a period (owner).** First click arms (red, "Click again to delete") and starts a 5 s timer
that disarms; a second click within 5 s calls `delete(p)` (`cam.rs:729-741`): the action goes to the
agent (home network) or the server (outside), which removes the period everywhere
(ARCHITECTURE "Deletes reach everywhere"; `agent.rs:332-336`, `cloud/mod.rs:633-640`). On success
the tile is removed from the list; nothing is said (`cam.rs:578`). On failure the error goes to the
status line (`cam.rs:579`).

**Camera settings (owner).** Open the fold; edit; Save → one `SetCamera` action with the name and
all settings (`settings.rs:48-68`); "saved" or the error text beside the button. The agent stores
them and sends them to the camera at once if it is connected (`agent.rs:295-317`).

**Remove camera (owner).** First click: label becomes "Click again to remove this camera" (stays
armed with no timeout; observed still armed after 6 s). Second click: `RemoveCamera`; on success
`removed` → back to the overview and a list reload (`mod.rs:332-335`); on failure the error text
beside Save (`settings.rs:41-44`).

**Back.** `‹ Cameras` / back gesture → overview restored (§2); CamView unmounts, live stops.

## 8. State Specification

The screen is several small machines sharing one status line. The status line holds whatever the
last writer wrote; nothing clears it except the next write.

### 8.1 Player (one per view)

| State | Shown | Enter | Leave |
|---|---|---|---|
| Empty | black box, native controls at 0:00, status "" | open | play, Live |
| Loading period *p* | tile *p* outlined; status "loading HH:MM:SS…"; video may already play the first chunk | click tile (`cam.rs:449-456`) | all chunks in → Playing; error → Period error; another tile or Live → that state (old run drops out at its next chunk, `cam.rs:468-470`) |
| Playing period *p* | status "Sun 13 Dec 2026 · HH:MM:SS"; native controls show the camera's stream time (observed "1:12:06 / 1:12:06" at the end [X: tomorrow-desktop]) | last chunk appended, `finish()` | another tile, Live, back |
| Period error | the error text in the status line; the outline stays on the tile | `?` in `play` (`cam.rs:486`) | another tile, Live |
| Live waiting | Live disabled; status "waiting for the camera…"; the previous picture may still show | Live (`cam.rs:497-500`) | first init piece → Live; 20 s → Live stopped; link closed → Live stopped |
| Live | Live disabled (faded); status "live" | `cam.rs:553-557` | tile → Loading; 8 s with no piece, or link closed → Live stopped; back or tab close → unmounted |
| Live stopped | Live enabled; status "live stopped: no video from the camera for 8 s" / "live stopped: the connection was lost" / "the camera did not start live video"; last frame stays in the player | `cam.rs:543-546` | Live, tile |

The Live button's label and its disabled-when-offline rule come from `cam.online` at open time
(`cam.rs:359, 374`). A camera that comes online while the view is open stays "Offline" (disabled)
until the view is reopened; one that goes offline keeps an enabled Live, which then ends in "the
camera did not start live video" after 20 s (code-only).

### 8.2 Day and list

| State | Shown | Enter | Leave |
|---|---|---|---|
| First load | date = today; list empty, so "Nothing recorded this day." shows until the answer (code-only: at 120 ms the test home had already answered) | mount | answer |
| Day with periods | tiles newest first; only movement ("motion", "large") and open periods; light changes are not listed (`cam.rs:427`) | answer with ≥1 | day change |
| Empty day | "Nothing recorded this day." | answer with 0 | day change |
| Day changing | new date shown; old day's tiles stay until the answer (code-only) | ‹ day / day › | answer |
| List error | error text in the status line; tiles of the previous day (if any) stay under the new date (`cam.rs:431`, code-only) | query fails | day change |

The list is read once per day change. It is not re-read while the view is open: observed 81 tiles
through a 2-minute session while the test camera recorded new periods; a new page showed 83. A
tile's "recording now" / "cut short" label is set once, when the tile is made (`cam.rs:721-725`).

### 8.3 Recap (one per day)

| State | Shown | Enter |
|---|---|---|
| None / loading | nothing (the block takes no space) | mount or day change (cleared at once, `cam.rs:635-640`) |
| Shown | video (if built) with the picture as poster, the picture (if built), Save picture, Save video, Share (if the browser can share) | answer for the day still shown (`cam.rs:661-664`) |
| Error | nothing: query and fetch errors are swallowed (`unwrap_or_default`, `.ok()`, `cam.rs:643-656`) | |

The recap appears after the list (observed: no recap at 120 ms, recap at 4 s), pushing the tiles
down when it arrives. On the test home a recap of today exists, built at about 21:50 from the first
3 periods ("3 periods with movement, 23 s in all" in the picture) while the list under it shows 81
for the same day [X: top-desktop]. ARCHITECTURE says recaps are built for finished days only
(see §19 Q3).

### 8.4 Period tile

| State | Shown |
|---|---|
| Picture loading / none | grey 16:9 box with no words (`picture(…, "")`, `cam.rs:745, 758-763`); observed on Garage's "cut short" tile [X: garage] |
| Picture | the period's peak picture, cropped to 16:9 |
| Playing | 2 px blue outline (`.period.on`) |
| Open, camera online at open | "HH:MM:SS · recording now", no Save |
| Open, camera offline at open | "HH:MM:SS · cut short", no Save |
| Closed | "HH:MM:SS · N s" (movement time, at least 1 s), Save |
| Big movement | adds " · close to the camera" |
| Delete idle / armed | "Delete" grey / "Click again to delete" red border and text, for 5 s |
| Deleted | removed from the list; if it was playing, the player goes on with what it has (code-only) |

### 8.5 Camera settings (owner)

| State | Shown |
|---|---|
| Closed | blue "Camera settings" summary (default) |
| Open | fields filled from the camera snapshot at open (`settings.rs:13-26`) |
| Own places | unticking "as the home says" shows "on the camera", "at home (the agent)", and "on the server" when the home has one (`settings.rs:80-84, 95-103`) [X: settings-own-places] |
| Saved | "saved" beside Save; stays until the next save or close (`settings.rs:64, 86`) |
| Save error | the raw error beside Save, e.g. "tick at least one place to keep this camera's video" (`agent.rs:296-298`) or "this home's agent is offline" (`cloud/mod.rs:662`) |
| Remove armed | "Click again to remove this camera", no timeout (`settings.rs:34-36, 89`) |
| Removing | no change on screen until the answer (code-only) |
| Removed | the view closes (back), list reloads |
| Remove error | the raw error in the same "saved" slot beside Save, above the Remove button |

There is no busy state on Save or Remove; both can be pressed again while a request is out.

### 8.6 Permission and connection states

| State | Difference |
|---|---|
| Viewer (not owner) | no Delete, no Camera settings (`cam.rs:386, 751`) [X: lan-viewer] |
| Owner | Delete and Camera settings shown; they appear or disappear at once if `owner` changes (it is a signal) |
| Owner logs out (outside) while in the view | Delete and settings vanish; the view stays; no login form is visible (it is in the hidden overview) (observed) |
| Link lost | the next query or action fails with "disconnected" (`client.rs:112-113`); live says "live stopped: the connection was lost"; the view has no banner of its own (the frame's banner is above, `main.rs`) |
| Home offline (seen from outside) | nothing in the view says so; period video kept on the server still plays; video kept at home only fails with "this video is kept at home (or on the camera), and the home's agent is offline" (`cloud/mod.rs:387`); owner actions other than Delete fail with "this home's agent is offline" |

## 9. Business Rules

Written as conditionals; the UX rule is kept apart from the rule behind it.

1. **Which periods are listed.** IF `p.open` OR `p.kind` is "motion" or "large" THEN listed; ELSE (kind "light") not listed (`cam.rs:427`). Behind it: "light changes and false starts keep no video" (comment, `cam.rs:426`).
2. **Order.** Newest first by movement start (`cam.rs:428`).
3. **Which day.** A day is midnight to midnight in the home's time zone (`SiteInfo.tz`), not the browser's (`time.rs:12-53`, QA-SPECS F14). A period belongs to the day its start falls in (query `from: d, to: d + DAY`, `cam.rs:424`); how the store treats a period crossing midnight is `Unknown` (QA.md lists "a period across midnight (B5)" as never run).
4. **Length shown.** IF open AND camera online at open THEN "recording now"; IF open AND offline THEN "cut short"; ELSE `max(1, (end − start) / 1000)` s, the movement time without pre- and post-roll (`cam.rs:721-725`, `proto/lib.rs:167-169`).
5. **"close to the camera".** IF `kind == "large"` (the detector's big-movement class) THEN the words are added (`cam.rs:746`). What makes a period "large" is decided in `crates/detect` (not traced).
6. **Save offered.** IF the period is closed THEN Save is shown (`cam.rs:748`). Open periods cannot be saved as MP4; they can be played (observed: the open period played).
7. **Delete.** IF owner THEN Delete shown; two clicks within 5 s delete. A delete reaches the agent, the server and the cameras, has no undo, and a place that was away catches up within 7 days (ARCHITECTURE "Deletes reach everywhere"). From outside, the server records the delete even while the agent is offline and passes it on later (`cloud/mod.rs:633-640`). A delete marks the day for a recap rebuild (ARCHITECTURE "Rebuilds"); the view's recap is not reloaded.
8. **Live allowed.** IF camera online at open AND not live THEN Live enabled. Nothing streams while nobody watches (ARCHITECTURE "Live view, on demand").
9. **Live watchdog.** 20 s to start, 8 s of silence once started, or a closed link → stop and say why (`cam.rs:532-547`). Behind it: "a frozen picture must not pass for a quiet room" (`cam.rs:532`; QA.md round 1 finding 3).
10. **Recap shown.** IF the store has a recap picture or recap video piece for the camera between the day's midnight and noon THEN the newest build (highest `seq`) of each is shown (`cam.rs:643-645`). Recaps are built after the day ends; videos kept 90 days, pictures for good (ARCHITECTURE "Day recaps").
11. **Share offered.** IF `navigator.canShare({files})` is true THEN Share shown (`util.rs:163-168`). Phones mostly; not in headless desktop Chrome (observed absent).
12. **Settings saved.** fps clamped to 1–30, before/after capped at 30 s, a non-number becomes 0 (`settings.rs:28, 53-56`); still interval 0 means "no stills between periods" (`settings.rs:51`); `audio` kept as it was (not in the form, `settings.rs:54`); "as the home says" ticked → `keep: None` (follow the home), else the ticked places (`settings.rs:57`). The agent refuses own places with nothing ticked (`agent.rs:296-298`). The agent does not check the name (searched `agent.rs:295-317`: no check; empty names reach the store).
13. **Between-period video.** IF the camera's `between` is `Video { … }` (continuous low-res video, `proto/lib.rs:238-251`) THEN the form shows "Still every" 0, and Save writes `Nothing` (`settings.rs:18-21, 51`) (code-only; no camera in the test home uses it).
14. **Retired.** Keeps the camera's recordings and stops Health counting it as offline (`proto/lib.rs:264-267`, label `settings.rs:85`). The card then says "Retired" (`cam.rs:104-105`).
15. **Remove camera.** Drops its approval and closes its session; its recordings stay; it has to be approved again to come back (`agent.rs:318-331`, note `settings.rs:88`).
16. **Where video is kept per camera.** A camera's own places override the home's (ARCHITECTURE "Where video is kept"); "on the server" is offered only if the home has a server (`settings.rs:102`).

## 10. Permission Rules

| Control | Viewer (home network) | Owner (home network or outside) | Mechanism |
|---|---|---|---|
| Live, day, play, Save MP4, recap Save/Share | available | available | no check (`cam.rs`) |
| Delete | hidden | available | `<Show when=owner>` (`cam.rs:751`) |
| Camera settings, Remove camera | hidden (whole fold) | available | `<Show when=owner>` (`cam.rs:386`) |
| Owner log in (top bar) | shown, but its panel opens inside the hidden overview: nothing visible happens (observed: no visible password field after the click) | n/a | `mod.rs:388-397`, panel in overview `mod.rs:312-314` |

- Hidden, never disabled: a viewer has no sign that Delete or settings exist.
- The server and agent enforce the same rule: owner actions are refused without the password (QA-SPECS I1; ARCHITECTURE "Access").
- From outside, only the owner can be connected at all (login first), so outside every visitor is the owner.
- Owner actions are not disabled when the link is lost or the home is offline (the overview uses `HomeCtx::blocked`, `mod.rs:176-185`; the camera view does not: searched `cam.rs`, `Settings` in `settings.rs`).

## 11. Validation Rules

| Input | Purpose | Default | Client rule | Server rule | Feedback |
|---|---|---|---|---|---|
| Name | camera's name | current name | none | none found (searched `agent.rs:295-317`) | none |
| Still every (s, 0 = none) | picture between periods | 60 (`proto/lib.rs:272`) | `type=number min=0`; non-number → 0 | none | none |
| Height | resolution cap | 1080 | select 480p / 720p / 1080p | none | a stored value not in the list has no matching option (code-only) |
| fps | frames per second | 15 | `min=1 max=30`; clamped 1–30 on Save | none | none: the field keeps what was typed |
| Before (s) | pre-roll | 10 | `max=30`; capped at 30 on Save | none | none |
| After (s) | post-roll | 5 | `max=30`; capped at 30 on Save | none | none |
| Video kept | follow the home or own places | "as the home says" ticked | none | own places need at least one (`agent.rs:296-298`) | raw text beside Save |
| Retired | | off | none | none | none |

The form has no `novalidate`, so the browser's own number checks run on submit (out-of-range
numbers block Save with the browser's bubble; behaviour of the bubble is browser-specific and was
not observed).

## 12. Error & Recovery

Every message below is shown in the status line under the player, unless noted. None is
announced to screen readers (§13). Problem / explanation / cause / recovery = what the text carries.

| Failure | Message (verbatim) | Carries | User cannot determine |
|---|---|---|---|
| Period has no pieces | "this period has no video" | problem | why (deleted by the disk floor? not arrived?) or what to do |
| Codec not known | "unknown codec" | problem | anything actionable |
| Browser lacks Media Source | "this browser cannot play video pieces (no Media Source)" (`player.rs:44`) | problem, cause | which browser to use |
| Codec not playable | "cannot play video/mp4; codecs=\"…\": …" (`player.rs:59`) | problem, technical cause | meaning of the codec string |
| Piece does not arrive in 30 s | "the piece did not arrive" (`client.rs:159`) | problem | whether retrying helps; QA.md finding 9: video already removed at home waits 30 s for this |
| Video kept at home, home offline (outside) | "this video is kept at home (or on the camera), and the home's agent is offline" (`cloud/mod.rs:387`) | problem, cause | when it will work |
| Video on the camera, camera offline | "this video is kept on the camera, which is offline" (`agent.rs:94`) | problem, cause | |
| Link lost | "disconnected" (`client.rs:112-113, 122`) for queries; "live stopped: the connection was lost" for live | problem | that the page reconnects by itself (the frame says so elsewhere) |
| Camera never starts live | "the camera did not start live video" | problem | why |
| Live goes quiet | "live stopped: no video from the camera for 8 s" | problem, cause | whether to press Live again |
| Period list fails | the raw error | problem | that the tiles under the new date may be the old day's |
| Recap fails | nothing | — | that a recap exists |
| Save MP4 fails | "this period has no video", "cannot make the file", or the fetch error | problem | |
| Share fails | the browser's error text, except cancel | problem | |
| Delete refused | the raw error, e.g. owner login ended | problem | which tile it was about (the line is at the top, the tile may be far below) |
| Settings / Remove refused | raw error beside Save: "tick at least one place to keep this camera's video", "this home's agent is offline", owner-login text | problem, sometimes cause | that nothing was saved (the old "saved" is replaced) |

**Recovery paths:** every failed action can be tried again by clicking again; no message offers a
button. The overview's error style ("⚠ Couldn't …: … Try again.", via `reason()` `mod.rs:188-200`)
is not used in the camera view (searched `cam.rs`, `Settings`).

**Irreversible actions:** Delete (everywhere, no undo; two clicks within 5 s) and Remove camera
(recordings kept, approval lost; two clicks, no time limit). Saving settings changes the camera at
once if it is connected (`agent.rs:300-314`).

## 13. Accessibility

- **Focus on open:** not moved; `document.activeElement` is `<body>` after opening (observed). No `h1` on the screen: the name is an `h2` (`cam.rs:369`); the overview's `h1` is hidden. Document title stays "Test home · homecam" (observed).
- **Focus on back:** returns to the card that opened the view (`mod.rs:433-435`, observed).
- **Status line:** a plain `<p>`, no `role="status"` or `aria-live` (`cam.rs:372`). The frame's live regions (`main.rs:359-360`) are not written by the camera view (searched `cam.rs`, `Settings`: no `frame.say`).
- **Tiles:** `<button>` whose name is its text, e.g. "22:59:05 · 8 s" (image `alt=""`). Save and Delete are separate buttons named "Save", "Delete" without the period's time.
- **Delete arming:** the only signal is the label change to "Click again to delete" and the red color; no announcement.
- **Player:** native `<video controls>`, muted, no captions (no audio by default, ARCHITECTURE "Audio").
- **Recap:** picture `alt="the day in pictures"`, link opens a new tab with no warning; recap video autoplays muted and loops, regardless of `prefers-reduced-motion` (`cam.rs:674`).
- **Live button** disabled while live: removed from the tab order on most browsers, and its pressed/active state is not exposed (no `aria-pressed`).
- **Settings:** labels wrap inputs (named); the "Video kept" fieldset has a legend; no error is tied to a field (`aria-invalid` not used here).
- **Targets:** buttons are at least `--tap` (36 px fine pointer, 44 px touch) (`style.css:15, 20, 75`); the small buttons use 14 px text in muted grey (`style.css:86`).
- **Keyboard:** no shortcuts (no Escape, no arrow keys for days or tiles). Everything is reachable with Tab, in page order: back, player, Live, days, recap, tiles (tile, Save, Delete each), settings.
- **Contrast:** token pairs per SYSTEM.md §1; the disabled Live/Offline button is at opacity .45 (`style.css:85`) [X: live-desktop].

## 14. Responsive

- **≥ 40rem:** tiles in a grid `repeat(auto-fill, minmax(14rem,1fr))` (4 per row at 1280), Save and Delete stacked under each tile, outside its border (`style.css:231-236`); player up to 70vh (`style.css:227`).
- **< 40rem:** player sticky at the top, max 40vh (`style.css:258`); one tile per row with a 7rem thumbnail and Save/Delete beside it (`style.css:259-264`) [X: scrolled-mobile]. This changes interaction, not only size: on a phone the player stays in view while the list scrolls, but the status line, Live and the day bar scroll away, so "loading…", "live" or an error are out of sight while picking.
- **Recap:** two columns when there is room (`minmax(18rem,1fr)`), one on phones.
- **Settings form:** a wrapping row of inline label+field pairs (`style.css:237-238`) [X: settings-desktop].
- **Locale:** times are 24 h "HH:MM:SS"; dates English "Sun 13 Dec 2026" built by hand (`time.rs:110-114`), not the browser's locale; times in the home's time zone. No translations; no RTL handling.
- **Long names:** the `h2` wraps; a name in a file name keeps letters and digits, the rest become "-" (`util.rs:178-181`).

## 15. Microcopy

| Where | Text |
|---|---|
| Back | "‹ Cameras" |
| Live button | "Live" / "Offline" |
| Day | "‹ day", "Sun 13 Dec 2026", "day ›" |
| Status | "loading 22:59:05…", "Sun 13 Dec 2026 · 22:59:05", "waiting for the camera…", "live", "live stopped: no video from the camera for 8 s", "live stopped: the connection was lost", "the camera did not start live video", "preparing the file…", "saved desk-2026-12-13-23-00.mp4", plus raw errors (§12) |
| Recap | "Save picture", "Save video", "Share"; image alt "the day in pictures" |
| Tile | "22:59:05 · 8 s", "· recording now", "· cut short", "· close to the camera" |
| Tile buttons | "Save", "Delete", "Click again to delete" |
| Empty | "Nothing recorded this day." |
| Settings | "Camera settings", "Name", "Still every (s, 0 = none)", "Height", "480p" "720p" "1080p", "fps", "Before (s)", "After (s)", "Video kept", "as the home says", "on the camera", "at home (the agent)", "on the server", "Retired: keep its recordings, stop counting it as offline", "Save", "saved", "Removing keeps its recordings; the camera must be approved again to come back.", "Remove camera", "Click again to remove this camera" |

Observations on the words as they stand: status texts start lower-case and have no "⚠"; the
overview starts with a capital and uses "⚠ Couldn't …". "Save" means two things on this screen
(download a period as MP4; store the settings). "Delete" (a period) and "Remove" (a camera) are
different words for the two destructive acts. "(the agent)" and "fps" are the only technical words.

## 16. Analytics

None: no analytics or tracking calls in the traced code (searched `cam.rs`, `settings.rs`, `mod.rs`, `client.rs`, `util.rs`). The only outputs no person sees are the network messages (`Query::Periods`, `PeriodPieces`, `Recaps`, `Fetch`, `Watch on/off`, `Do` actions) and the agent and server logs.

## 17. Decisions Already Embodied

| Decision | Rationale | Source |
|---|---|---|
| The camera view is a history entry (`#camera`), not a route, and the overview stays mounted | The phone's back gesture returns to the overview where it was | `mod.rs:413-414` (comment) |
| One player for live and past; the newest request wins | Stated in the code comment; why one rather than two: `Unknown` | `cam.rs:393-394` |
| Live has a watchdog that stops and says why | "a frozen picture must not pass for a quiet room" | `cam.rs:532`; QA.md round 1 finding 3 |
| Stop live on tab close | The camera otherwise kept streaming about 26 s | `cam.rs:346`; QA.md round 1 finding 14 |
| Light-change periods are not listed | They keep no video | `cam.rs:426` |
| Delete takes two clicks, 5 s window, no browser dialog | A delete reaches everywhere and has no undo | `cam.rs:729-730`; QA.md finding 5 |
| Remove camera takes two clicks, no browser dialog | "two clicks: no browser dialog"; why no time limit: `Unknown` | `settings.rs:29` |
| Saved MP4 starts at 0:00 | "from 0:00 in any player" | `cam.rs:601` |
| Recaps shown at the top of each day, in the viewer only, no push | Settled with the owner 2026-12-10/11 | ARCHITECTURE "Day recaps" |
| Times in the home's time zone | Whatever the browser's | QA-SPECS F14, `time.rs:1, 10-11` |
| Owner-only controls hidden, not disabled | `Unknown` | `cam.rs:386, 751` |
| Settings and Remove live at the bottom of the camera view, folded | `Unknown`; the overview's Video kept hint points here ("A camera can choose its own places in its settings.", `settings.rs:388`) | |
| Pictures come through one shared cache by hash | Same picture never fetched twice in a session | `mod.rs:38-57` |

## 18. Observed Friction

Kept apart from §1-17. Each item: what the interface does → what the user can or cannot tell →
evidence → category and origin. No remedies.

```
F-001  Live has no stop control: the Live button is disabled while live.
       -> A person watching live cannot end it from the bar; it ends only by picking a period,
          going back, closing the tab, or the watchdog. QA-SPECS F7 expects "Live pressed again"
          to stop it.
       -> cam.rs:374 (disabled=live); observed "Live(disabled)" while live [X: live-desktop];
          QA-SPECS.md F7.
       -> Category: interaction. Origin: model.

F-002  Live video and a past period look the same in the player; the only differences are the
       grey status word ("live" vs "Sun 13 Dec 2026 · 23:00:55") and the faded Live button.
       -> On a phone, where the status line has scrolled away, nothing in view says whether the
          picture is now or from earlier.
       -> [X: live-desktop] vs [X: period-playing-desktop]; style.css:258 (sticky player only).
       -> Category: feedback. Origin: presentation.

F-003  One grey line under the player carries every message (loading, live, saved file, all
       errors), keeps the last one until something else writes, and is not announced.
       -> "saved desk-2026-12-13-23-00.mp4" stayed while browsing Sat 12 and Mon 14 Dec; an
          error from a tile far down the list appears at the top; a screen reader hears nothing.
       -> cam.rs:327, 372; observed across day changes [X: tomorrow-desktop]; no aria-live.
       -> Category: feedback. Origin: presentation.

F-004  Delete, Save and Share errors appear in the status line, not at the tile pressed.
       -> With 81 tiles on a day (4 per row on desktop), the person cannot tell which action
          failed, or that it failed, without scrolling to the top.
       -> cam.rs:579, 615, 684; layout [B: camview-desktop].
       -> Category: error-handling. Origin: presentation.

F-005  A tile's "7 s" is the movement time; the clip adds about 10 s before and 5 s after.
       While playing, the native controls show the camera's stream time (e.g. "1:12:06 / 1:12:06")
       not 0:00 to the clip's end.
       -> The length a person sees on the tile, on the player and in the saved MP4 are three
          different numbers.
       -> cam.rs:724; proto/lib.rs:167-169; player.rs:77-81, 120-125; observed currentTime
          4356 s and "1:12:06" [X: tomorrow-desktop]; saved MP4 rewritten to 0:00 (cam.rs:601).
       -> Category: comprehension. Origin: model.

F-006  The view is a snapshot of the moment it opened: the list is not re-read, "recording now"
       does not turn into a length, and Live/Offline does not follow the camera.
       -> New periods do not appear while the view is open (81 tiles stayed while the camera
          recorded; a new page showed 83); a camera that comes online stays "Offline".
       -> cam.rs:323, 359, 417-435, 721-725; mod.rs:336; observed.
       -> Category: trust. Origin: model.

F-007  Day navigation has no end: day › goes past today, and the date label never says "Today".
       -> A person can land on "Mon 14 Dec 2026 · Nothing recorded this day." and read it as a
          quiet day (Inferred); there is no one-step way back to today.
       -> cam.rs:375-377; observed [X: tomorrow-desktop].
       -> Category: navigation. Origin: presentation.

F-008  The day is a flat grid of every period (81 tiles, 4 per row, each with two buttons under
       it), and Camera settings sits after the last tile.
       -> Finding one moment means scanning times in order; on the test day the settings fold
          is about 5,900 px down the page on desktop.
       -> [B: camview-desktop, 1280x5997]; cam.rs:380-388.
       -> Category: information-architecture. Origin: presentation.

F-009  The settings form differs from the overview's Video kept form: no busy state, no
       "Saving…", a "saved" that never goes away, no Cancel or "Not saved", silent clamping
       (fps 1-30, before/after <= 30, text -> 0), raw error text.
       -> After pressing Save, a person cannot tell whether the current values are the saved
          ones, or that a typed "45" fps was stored as 30.
       -> settings.rs:28, 48-68, 86 vs settings.rs:286-335, 400-413; observed "saved".
       -> Category: consistency. Origin: presentation.

F-010  Remove camera stays armed with no time limit, while Delete disarms after 5 s; neither has
       a Cancel or busy label, unlike the overview's pending-camera Remove.
       -> An armed "Click again to remove this camera" left on screen turns the next click into
          a removal; after removal the person lands on the overview with no message.
       -> settings.rs:29-47, 89; observed armed after 6 s [X: remove-armed]; cam.rs:211-287.
       -> Category: consistency. Origin: presentation.

F-011  Owner actions run even when the link is lost or the home is offline, and fail with raw
       text ("this home's agent is offline", "disconnected").
       -> The person learns only after acting, in the status line or beside Save, and in words
          that differ from the overview's ("⚠ Couldn't …: the home is offline. Try again.").
       -> cam.rs:573-582; settings.rs:41-44, 61-66; mod.rs:176-200; cloud/mod.rs:662.
          Code-only.
       -> Category: error-handling. Origin: presentation.

F-012  Inside the camera view, the top bar's "Owner log in" opens a panel that lives in the
       hidden overview; after an owner Log out from outside, the view stays with no login form.
       -> On the home network, pressing "Owner log in" appears to do nothing; outside, after
          logging out, the person is on a camera view that no longer has a way in.
       -> mod.rs:308-314, 388-397; observed (no visible password field; view kept after Log out).
       -> Category: navigation. Origin: model.

F-013  Opening the view leaves focus on <body>, shows no h1, and keeps the document title of the
       home.
       -> A screen-reader or keyboard user gets no signal that the screen changed or which camera
          is open; the browser tab and history entry say "Test home · homecam".
       -> mod.rs:418-423; cam.rs:369; observed activeElement=body, title unchanged.
       -> Category: accessibility. Origin: presentation.

F-014  The recap shows what existed when it was built; the list shows the day now. On the test
       home, today's recap says "3 periods with movement, 23 s in all" above 81 tiles.
       -> The two counts on one screen disagree, with nothing that says when the recap was made.
       -> [X: top-desktop]; ARCHITECTURE "Day recaps" (rebuilt only on delete or late footage).
       -> Category: comprehension. Origin: model.

F-015  A tile with no picture is an empty grey box with no words (open, cut short, or a picture
       that failed).
       -> Nothing distinguishes "picture still loading", "no picture" and "picture broken".
       -> cam.rs:745, 758-763; observed on Garage "21:50:23 · cut short" [X: garage].
       -> Category: comprehension. Origin: presentation.

F-016  On a phone the sticky player covers up to 40% of the screen while the list scrolls, and the
       bar and status line scroll away under it.
       -> While choosing the next period, the person sees the video but not its date, state or
          errors, and has to scroll up to reach Live or the day.
       -> style.css:258; [X: scrolled-mobile].
       -> Category: cognitive-load. Origin: presentation.

F-017  The movement boxes that QA-SPECS F3 and ARCHITECTURE say are drawn on period pictures are
       not drawn.
       -> In a wide shot the person cannot see where the movement was.
       -> proto/lib.rs:178; searched web/src for "boxes": unused; QA-SPECS.md F3;
          ARCHITECTURE "Each period has one picture".
       -> Category: comprehension. Origin: presentation.

F-018  A successful Delete removes the tile with no message; a deleted period that is playing
       keeps playing.
       -> The person sees a gap in the grid (or, on a fast double tap, the next tile sliding into
          place) and no confirmation of what was deleted.
       -> cam.rs:578. Playing-after-delete: code-only.
       -> Category: feedback. Origin: presentation.

F-019  During a day change, and after a failed list query, the previous day's tiles stay under the
       new date; before the first answer the empty-day text shows.
       -> For a moment (or, after an error, until the next change) the date and the tiles
          disagree, or a day with recordings reads "Nothing recorded this day.".
       -> cam.rs:417-435 (set only on Ok), 385. Code-only (the test home answered in < 100 ms).
       -> Category: trust. Origin: presentation.

F-020  Saving settings rewrites every setting from the form: a camera set to continuous
       between-period video is saved as "nothing", and a height outside 480/720/1080 has no option.
       -> The owner can change a setting they did not touch, with no sign of it.
       -> settings.rs:18-21, 51, 74-76; proto/lib.rs:238-251. Code-only.
       -> Category: trust. Origin: model.

F-021  Save (MP4) says "preparing the file…" with no progress, then "saved <name>" when the
       download is handed to the browser.
       -> For a long period (up to 10 min, QA.md round 1 item 5) the person cannot tell how long it will
          take; "saved" does not mean the file is complete on disk.
       -> cam.rs:590-610; observed both messages.
       -> Category: feedback. Origin: presentation.
```

## 19. Open Questions

The user is away; each question has the designer's recommended answer, recorded as such, not as
fact.

| # | Question (what is) | Recommended answer, taken for now |
|---|---|---|
| Q1 | Is the missing Live stop deliberate, or did QA-SPECS F7 ("Live pressed again … stops") describe an earlier build? | Treat F7 as the intended behaviour and the disabled button as current fact; record the divergence (F-001). |
| Q2 | Is "7 s" meant to be the movement time or the clip length? | Movement time is what the code shows on purpose (the record keeps movement start/end); the clip length is not stored in the record. Treat it as unintended for people. |
| Q3 | Why does the test home have a recap for today, when recaps are built for finished days only? | The test harness built it (for screenshots); on a real home today has no recap until after midnight. The redesign plans for both. |
| Q4 | Why does Remove camera have no time limit while Delete has 5 s? | Unknown history; QA.md finding 5 copied the idea to Delete later and added the timer then. Treat as accidental. |
| Q5 | Are viewers on the home network meant to save MP4s and recaps? | Yes: ARCHITECTURE gives LAN viewers "watch live and history"; saving is not listed as owner-only. |
| Q6 | How many periods does a busy real day have (the kitchen)? | Unknown here; the test day had 81 in about 75 min. Assume a real busy day has tens to a few hundred. |
| Q7 | Is the camera view expected to follow the camera's state live (new periods, online)? | Yes for the redesign question; today it does not (F-006). |
| Q8 | Which browsers do family members use (Safari on iPhone matters for `ManagedMediaSource`)? | Unknown; assume iPhone Safari and Android Chrome both. |

## 20. Assumptions

- A1: The test home's data (one camera making a 7-8 s period about every 55 s; a today recap) is representative of the screen's mechanics, not of real volumes.
- A2: What headless Chrome showed (native video controls, no share sheet, downloads) matches desktop Chrome; phone browsers were not run (QA-SPECS F13 last passed at 412 px in QA.md).
- A3: The error texts traced in the agent and server reach the screen unchanged (they are passed through `Msg::Reply.error`, `client.rs:121`).
- A4: People read "Offline" on the Live button as the camera's state (Inferred).
- A5: No user research exists anywhere outside the repo.

## 21. UX Acceptance Criteria (current behaviour)

Given/When/Then, checkable on the running test home.

1. **Given** the overview, **when** the owner clicks the Desk card, **then** the URL ends in `#camera`, the page is at the top, the header shows "‹ Cameras" and "Desk", the date reads today in the home's time zone, and focus is on `<body>`.
2. **Given** the view just opened, **then** tiles are newest first, each "HH:MM:SS · N s", an open period reads "recording now" (camera online) or "cut short" (offline), and light-change periods are absent.
3. **Given** a closed period, **when** its tile is clicked, **then** the tile gets a blue outline, the status reads "loading HH:MM:SS…" and then "<date> · HH:MM:SS", and the video plays.
4. **Given** the camera was online at open, **when** Live is clicked, **then** Live becomes disabled, the status reads "waiting for the camera…" and then "live".
5. **Given** live video, **when** a tile is clicked, **then** live stops (Live enabled again) and the period plays.
6. **Given** live video, **when** the camera stops sending for 8 s, **then** the status reads "live stopped: no video from the camera for 8 s" and Live is enabled.
7. **Given** a camera offline at open (Garage), **then** the bar's first button reads "Offline" and is disabled, and its periods still play from the store.
8. **Given** any day, **when** "‹ day" is clicked, **then** the date moves back one day, the recap clears, the list is replaced with that day's periods or "Nothing recorded this day.", and the status line is unchanged.
9. **Given** today, **when** "day ›" is clicked, **then** tomorrow's date shows with "Nothing recorded this day.".
10. **Given** a closed period, **when** Save is clicked, **then** the status reads "preparing the file…" and then "saved <camera>-<YYYY-MM-DD-HH-MM>.mp4", and an MP4 starting at 0:00 downloads.
11. **Given** the owner, **when** Delete is clicked once, **then** it reads "Click again to delete" in red, and after 5 s without a second click it reads "Delete" again and nothing is deleted.
12. **Given** the owner, **when** Delete is clicked twice within 5 s, **then** the tile disappears and nothing is said.
13. **Given** a viewer on the home network who is not the owner, **then** no Delete button and no "Camera settings" exist.
14. **Given** a day with a recap, **then** the recap video (muted, looping) and picture show above the tiles with "Save picture" and "Save video"; "Share" shows only where the browser can share files.
15. **Given** the owner opens "Camera settings" and clicks Save without changes, **then** "saved" appears beside Save and stays.
16. **Given** the owner, **when** "Remove camera" is clicked once, **then** it reads "Click again to remove this camera" and stays so with no time limit; a second click removes the camera and returns to the overview.
17. **Given** the view, **when** "‹ Cameras" is clicked or the browser goes back, **then** the overview shows at the scroll position it had, focus is on the card that was opened, and live (if on) has stopped.
18. **Given** a phone width (390 px), **when** the list is scrolled, **then** the player stays at the top (at most 40% of the screen) and tiles are one per row with Save and Delete beside them.
