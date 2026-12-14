# Camera view: design decisions (round 1, 2026-12-13)

Method: designer-cognitive skill, six phases. Inputs only: the baseline screenshots
(`shots/02-camview-baseline`, `-baseline-dark`, `02-camview-states`, `evidence/*.jpg`),
`ux-spec.md` (friction F-001..F-021, open questions §19), README, ARCHITECTURE, QA-SPECS F, the
shared rules in [SYSTEM.md](../SYSTEM.md) and the Home overview as built
(`01-home/UX_Layout_Blueprint.md`, `shots/01-home-v1`). No source code was read.

**Goal.** From a camera card, a family member sees live in one tap, or finds "what happened at
3 pm" on a busy day (25 to 62 videos a day in the real kitchen) in a few seconds, and plays it
without losing their place. Saving or sharing a video is easy; deleting is safe; the owner's camera
settings stay out of the way. Every state (loading, live, offline camera, empty day, errors) says
plainly what is going on.

**Answers given by the lead** (spec §19): Q1, no record of a Live stop being removed: decide on
design grounds. Q3, today's recap in the test home was made by the test setup; real homes get a
recap only after the day ends. Q6, the real kitchen has had 25, 31, 38 and 62 videos a day. Q8,
browsers unknown: design for current Safari on iPhone, Chrome on Android, and desktop browsers.
Other open questions: the spec's recommended answers are taken (Q2: the tile's number is movement
time; Q4: Remove's missing timer is an accident; Q5: viewers may save and share; Q7: the view
should follow the camera while open).

The user was away. Each round lists the questions, the recommended answer, and the answer taken
(always the recommendation). Rounds were worked until no open decision was left. Exact strings in
the four handoff files are the ones to build.

---

## Phase 1: audit of the screen as it is

- **Scan path.** Phone, top-down: "‹ Cameras" → "Desk" → a black box with "0:00" (reads as broken
  or "press play"; F-002) → "Live ‹ day Sun 13 Dec 2026 day ›" (four controls, one grey date) →
  a large recap picture and a looping recap video (about 450 px on a phone) → 81 rows, each with
  two small buttons → "Camera settings" about 15,000 px down on the phone. The first period row
  starts below the first phone screen.
- **Where people pause.** The black player (is it on?); "7 s" (the video is 22 s; F-005); which
  "Save" (video or settings); the grey whisper line under the player, which may hold a message from
  a tile far below or from another day (F-003, F-004); "Offline" on the Live button (a state shown as
  a button label); a day past today that says "Nothing recorded this day." (F-007).
- **UI debt.** The whisper line (one `<p>` for every message); per-tile Save and Delete stacked under
  every tile (162 buttons on an 81-period day); a recap that autoplays and loops at the top of
  every day; settings as a blue link after the last tile; Remove and Delete that swap their own
  label as the "confirm"; a Live button that can't stop live.
- **System model vs. mental model.** The page mirrors the data: one `<video>` element, one status
  signal, the period table, the recap pieces, the camera settings record. A family member's model is
  "show me now" or "show me what happened around 3"; the owner adds "keep this one", "get rid of
  this one", and rarely "change this camera". Time of day is the key people search by; the page
  offers only a flat newest-first list with seconds.

## Phase 2: jobs on this screen

| Level | Job | Today | Target |
|---|---|---|---|
| L1 | See what's happening now | "Live" button, then wait; no stop | live starts by itself when the view opens; "Stop live" in the same place |
| L1 | Find and watch what happened at a time | flat grid, newest first, seconds | hour bar to jump + list grouped by hour; tap a row, it plays above |
| L2 | Know if this is now or earlier, and if it's working | grey status word | badge on the picture ("● Live" / "Today 15:02") + a now bar line + messages on the picture |
| L2 | Move to another day | ‹ day · date · day › (no end) | ‹ / Today ▾ / › with a date picker, stops at today |
| L2 | Keep or share a video | Save under every tile; Share only for recaps | Save video / Share in the playing row's drawer |
| L3 | Camera online? since when? | Live button label | status line next to the name |
| L3 | The day at a glance | recap block always open, autoplaying | "Day summary" row at the top of a finished day; plays on tap |
| L3 | Where the movement was | not drawn | boxes on the row pictures |
| L4 | Delete a video (owner) | label swap, 5 s | in the playing row's drawer, inline confirm with words |
| L4 | Change or remove the camera (owner) | fold after the last tile | "Settings" button in the header → its own screen |

---

## Round 1: what the screen is for, and its frame

Frontier: decisions with no prerequisites.

**Q1: The single primary intent.** Is this a history browser with a Live button, or a live screen
with history under it?
**Recommended**: one stage, two ways to fill it. The stage (player) is the focal anchor and the
undisputed primary object; what it shows by default is live (when the camera can), and the list
under it is the picker that replaces it with a past video. Both L1 jobs end in the same place,
which keeps one place to look (Gestalt common region) and one control model (tap → it plays above).
**Taken**: as recommended.

**Q2: Live on open.** Open to an empty player (Live is one more tap), or start live by itself?
**Recommended**: start live by itself when the camera is online, the page is connected, the home
is online, and the browser hasn't asked to save data (`navigator.connection.saveData`). The goal
says "live in one tap" from the card; the cost is a few seconds of stream for someone who came for
the past, and it stops the moment they tap a video, leave, or hide the page. Nothing streams while
nobody watches still holds (ARCHITECTURE).
**Taken**: as recommended.

**Q3: One player or two?**
**Recommended**: keep one player for live and past (decision already embodied, spec §17). Two
players would split attention and double the stream code. The cost (live and past look alike,
F-002) is fixed by labelling, Round 2.
**Taken**: as recommended.

**Q4: Header and back.** Keep "‹ Cameras" and the back gesture?
**Recommended**: keep both exactly (habit). "‹ Cameras" becomes a quiet button (SYSTEM §4) on its
own row; the camera name becomes the page's h1 with its online status beside it (F-013, and the
card's dot + words follow the person into the view, F-006). The top bar is the shared frame,
unchanged.
**Taken**: as recommended.

**Q5: Where camera settings live.** Fold after the list (today), fold under the player, or a
button in the header that opens a screen of its own?
**Recommended**: a quiet "Settings" button (owner only) at the right of the header row; it opens a
settings screen as its own history entry, so the back gesture returns to the camera view. Settings
are L4: rare, owner-only, and need room for a form. Today they sit 5,900 px (desktop) to 15,000 px
(phone) down a busy day (F-008); a header button is one tap from anywhere and costs no list space.
**Taken**: as recommended.

## Round 2: the stage (player)

Prerequisite: Q1-Q3 settled.

**Q6: How live stops (F-001, spec Q1).**
**Recommended**: one toggle in a fixed place, at the right of the now bar under the player:
"Watch live" (primary) when not live, "Stop live" (secondary) while connecting or live. QA-SPECS F7
already expects "pressed again stops", and with live starting by itself, a stop is needed to save
data and the camera's stream. The label says the action; no `aria-pressed` (the label changes).
**Taken**: as recommended.

**Q7: Telling live from earlier (F-002).**
**Recommended**: three cues, none colour-only: (1) a badge on the picture, top left: "● Live" (red
dot) or "Today 15:02"; (2) the now bar's text: "Live now" or "Today, 15:02 · 22 s video";
(3) live has no scrub bar (no native controls); a past video has native controls starting at 0:00.
When live stops, the last frame is dimmed and the badge goes, with a message on the picture: a
frozen picture must never pass for a quiet room (spec §17).
**Taken**: as recommended.

**Q8: What the stage shows when nothing plays.**
**Recommended**: never a black box with "0:00". The stage is always 16:9 (no jump when video
arrives). Behind messages it shows the camera's latest picture (already cached from the card),
dimmed, with a centred message on the picture: "Connecting to Desk…", "Garage is offline", "Pick a
video below, or watch live.", errors. Exact list in the Playbook §1.
**Taken**: as recommended.

**Q9: Native controls or our own?**
**Recommended**: native controls for past videos (scrub, full screen, picture-in-picture, all free
and familiar on each phone); none for live, where the native bar shows the camera's stream time and
lets people scrub into a 30 s buffer that isn't "now". Live gets one button of ours on the picture:
full screen. No library.
**Taken**: as recommended.

**Q10: Times inside the player (F-005).**
**Recommended**: a past video starts at 0:00 and ends at its length, the same as the saved file:
set the media buffer's time offset so the first piece starts at 0 (a page change; the saved MP4
already does this).
**Taken**: as recommended.

**Q11: When a past video ends.**
**Recommended**: show two buttons on the last frame: "‹ Earlier video" and "Later video ›", so
someone looking around 3 pm can step through neighbours without scrolling. No autoplay of the next
one (surprising, and it would move the list).
**Taken**: as recommended.

## Round 3: finding a moment on a busy day

Prerequisite: the stage is where things play (Round 2).

**Q12: Rows or a picture grid?**
**Recommended**: rows on every width: picture left (112 × 63 phone, 128 × 72 desktop), time and
details right. People search by time ("around 3"); a single column of left-aligned times scans
like a timetable (F-pattern), and the picture confirms. A 2- or 4-column grid scatters the times.
**Taken**: as recommended.

**Q13: How to get to 3 pm in a few seconds (F-008).**
**Recommended**: two aids that work together. (1) An **hour bar**: 24 columns for the day, each a
bar as tall as that hour's number of videos, labels 00 / 06 / 12 / 18. Tap or drag on it and the
list jumps to that hour (or the nearest hour with videos). It also shows at a glance when the day
was busy, and echoes the hour strip already printed on the recap picture. (2) The list is grouped
by hour with **sticky hour headings** ("15:00 · 4 videos"), so the place in the day is always
visible while scrolling. Tap targets on the bar are narrow (15 px on a phone); the list is the
equal, full-size alternative, and dragging makes precision unneeded.
**Taken**: as recommended.

**Q14: Order.**
**Recommended**: keep newest first (habit, and "what just happened" is the most common question),
groups newest hour first, rows newest first inside a group.
**Taken**: as recommended.

**Q15: Time format on rows.**
**Recommended**: "15:02" (hours:minutes, 24 h, home time). Seconds only when two rows in the same
day share the same minute, and then on both ("15:02:10", "15:02:48"). Seconds on every row add
noise to the scan.
**Taken**: as recommended.

**Q16: The length number (F-005, spec Q2).**
**Recommended**: say what it is: "7 s of movement" on the row; the now bar says the video's own
length once known ("22 s video"); the player and the saved file agree. Lengths over a minute: "2 min
10 s", over an hour "1 h 12 min".
**Taken**: as recommended.

**Q17: Movement boxes (F-017).**
**Recommended**: draw them on each row's picture (2 px white line with a 1 px dark outside line, so
they read on any picture). They are already in each period record; ARCHITECTURE and QA-SPECS F3
expect them.
**Taken**: as recommended.

**Q18: Extreme days (the test camera makes over 1,000 a day).**
**Recommended**: show at most 20 rows per hour, newest first, then a quiet button "Show 14 more
from 15:00". Pictures load only when their row is near the screen. 62 a day (the real maximum) never
hits the cap unless one hour has over 20.
**Taken**: as recommended.

## Round 4: days

**Q19: Day navigation (F-007).**
**Recommended**: "‹" / day label / "›", the label a button showing "Today", "Yesterday", or "Sat
12 Dec" (year added when not this year), with "▾" to open the phone's own date picker. "›" is
disabled on today (the label "Today" right beside it is the reason). When not on today, a quiet
"Today" button appears after "›". The label has a fixed minimum width so the arrows don't move
between days (repeat taps land in the same place).
**Taken**: as recommended.

**Q20: What a day change does to the stage.**
**Recommended**: nothing. Live keeps going; a playing video keeps playing, and the now bar names its
day ("Sat 12 Dec, 15:02"). The row highlight shows only on its own day. The list swaps to a
skeleton at once, never showing the old day's rows under the new date (F-019).
**Taken**: as recommended.

**Q21: Can the camera and day be in the address?**
**Recommended**: yes: `#camera=<camera id>` and, when not today, `&day=YYYY-MM-DD`; settings
`#camera=<id>&settings`. Opening pushes a history entry (as today), a day change replaces it (back
still goes to the overview in one step), settings pushes. A phone that reloads the tab in the
background (common on iPhone) comes back to the same camera and day, not to the overview.
**Taken**: as recommended.

**Q22: Home time.**
**Recommended**: times stay in the home's time zone (QA-SPECS F14). When the browser's offset
differs from the home's for the shown day, a muted line says "Times are home time." Nothing shows
otherwise.
**Taken**: as recommended.

## Round 5: actions on a video

Prerequisite: rows and the stage (Rounds 2-3).

**Q23: Where Save, Share and Delete live (F-004, F-008).**
**Recommended**: in the row that is playing. Tapping a row plays it and opens a small drawer inside
that row with its actions: "Save video", "Share" (where the browser can share files), "Delete"
(owner). Only the playing row has the drawer. Gestalt: actions sit with their object; the person has
just watched the video they act on (safer delete, sure save); the list drops from 2 buttons per row
to 3 buttons per day; errors and progress show in that row, in view (F-004). The drawer grows
downward, so the tapped row doesn't move.
**Taken**: as recommended.

**Q24: Delete confirm (F-010, F-018; "at least as safe").**
**Recommended**: an inline confirm replacing the drawer's buttons: "Delete this video everywhere?
It can't be undone." + "Delete" (danger) + "Cancel" (quiet), focus on Cancel, Escape cancels; busy
"Deleting…". Safer than today's label swap: the danger button is not under the first tap (a double
tap can't confirm), the sentence names the effect, and Cancel exists. No timer: the confirm closes
when another video or live is picked, the day changes, or the view closes. After success the row
goes, the stage says "Video deleted.", and focus moves to the next row. Same pattern as the
overview's Remove confirm.
**Taken**: as recommended.

**Q25: Undo instead of confirm?**
**Recommended**: no. A delayed send would be lost if the page closes, and a delete reaches every
place at once by design. Confirm, not undo.
**Taken**: as recommended.

**Q26: Save progress and done (F-021).**
**Recommended**: the button reads "Saving…"; under the buttons a line counts "Getting the video
ready: 40%" (pieces fetched / all pieces); done: "✓ Saved to your downloads." for 4 s. The job keeps
running if the person taps another video; its line stays on its own row.
**Taken**: as recommended.

**Q27: Sharing a video (goal: "sharing is easy").**
**Recommended**: offer "Share" for videos too (today only the recap), where `navigator.canShare`
accepts the file. Two steps, because phones allow the share sheet only right after a tap and the
file takes time to build: "Share" → "Preparing…" with the % line → the button becomes "Share now"
(primary, focused) → the share sheet. On iPhone this is also how people put a video into Photos.
**Taken**: as recommended.

**Q28: Videos still recording or cut short.**
**Recommended**: keep the rule (only finished videos can be saved), but say why in the drawer
instead of hiding the button silently: "You can save it when it's done recording." / "This video
was cut short when Garage went offline, so it can't be saved." Delete stays (owner).
**Taken**: as recommended. Later (critique 2, C2-13): "went offline" became "stopped recording",
since an older open video can be cut short while the camera is online.

## Round 6: day summary (recap)

**Q29: Where and how the recap shows (spec §17: "at the top of each day", settled with the owner).**
**Recommended**: keep it at the top of the day, but as one row like the others, outlined:
"Day summary" with its picture and "10 s video of the day". Tapping it plays the summary in the
stage; its drawer has "Save video", "Save picture", "Share" and "Open picture". It no longer
autoplays or loops (motion, data, and a second moving picture competing with the stage). Same
model as every row: tap → plays above → actions in the row.
**Taken**: as recommended.

**Q30: Today's summary (spec Q3).**
**Recommended**: real homes have no summary for today, so nothing shows for today: no row and no
"comes after midnight" line (noise on the most-used view). If one exists anyway (test homes), it
shows like any other day's.
**Taken**: as recommended.

**Q31: Counts that disagree (F-014).**
**Recommended**: the row prints no count, so the page never shows two numbers for one day; the count
printed inside the picture is part of the picture. Real homes rebuild a summary when the day's
videos change, so the mismatch is rare and short. Printing the build time inside the picture would
need a backend change and is not asked for.
**Taken**: as recommended.

**Q32: Summary with only a picture (video kept 90 days, picture for good).**
**Recommended**: the row says "Picture of the day"; tapping shows the picture on the stage; the
drawer has "Save picture", "Share", "Open picture".
**Taken**: as recommended.

## Round 7: layout per width

**Q33: Phone: sticky player (F-016).**
**Recommended**: keep the player sticky (habit: the video stays in view while picking), but make
the sticky block the video plus the one-line now bar, so the state ("Live now", "Today, 15:02",
"Connecting…") never scrolls away, and cap the video at 28% of the screen height. On an 844 px
phone that is 201 + 52 = 253 px (30%, was up to 40% plus a status line out of sight). Hour headings
stick just under it. Not sticky when the screen is under 30rem tall (landscape phones).
**Taken**: as recommended.

**Q34: Desktop: one column or two?**
**Recommended**: two columns from 60rem: the stage and now bar on the left (sticky), the day bar,
hour bar and list on the right (the day bar and hour bar sticky at the top of their column). The
video stays in view at a useful size while the list scrolls beside it: "plays without losing their
place". Under 60rem, the phone layout.
**Taken**: as recommended.

**Q35: Header layout.**
**Recommended**: phone: row 1 "‹ Cameras" (left) and "Settings" (right, owner); row 2 the h1
name, with the status ("● Online") at its right. Desktop: one row: "‹ Cameras", name, status, then
"Settings" at the far right. Names wrap (SYSTEM §11, headings wrap).
**Taken**: as recommended.

## Round 8: freshness and failure

**Q36: Follow the camera while open (F-006, spec Q7).**
**Recommended**: the header status and the live toggle follow the overview's camera list (re-read
every 20 s, already running behind the view). The day's list is re-read every 20 s while showing
today and the page is visible, and on reconnect. New rows go in without moving what the person is
looking at (the page keeps the first visible row in place; Safari has no built-in scroll anchoring).
"Recording now" turns into a length when the video ends.
**Taken**: as recommended.

**Q37: Live failures and recovery.**
**Recommended**: keep the watchdog (20 s to start, 8 s of silence), say it on the picture in plain
words with "Try again", and start live again by itself when the connection comes back if it was on.
When the page is hidden (phone locked, other tab), stop live at once; when it is visible again,
start it again if it was on.
**Taken**: as recommended.

**Q38: Connection lost, home offline (F-011).**
**Recommended**: the frame's banner says the connection state (as on the overview). In the view:
the status becomes "Not known right now"; "Watch live", day changes, Save, Share, Delete and
settings Save are disabled, each with the reason on screen. Home offline (outside): a notice under
the header says what still works ("Videos kept on the server still play"); Delete stays enabled,
because the server passes deletes on later.
**Taken**: as recommended.

**Q39: Loading (F-019).**
**Recommended**: skeleton rows and a skeleton hour bar until the answer; never the empty-day text
before the answer; a list error shows in the list area with "Try again", never stale rows under a new
date.
**Taken**: as recommended.

## Round 9: camera settings (owner)

Prerequisite: Q5 (settings is its own screen).

**Q40: Form behaviour (F-009).**
**Recommended**: the overview's Video kept pattern exactly: "Saving…", fields disabled while saving,
"✓ Saved." for 4 s, "Cancel" only when changed, "Not saved" badge (also on the Settings button in the
camera view while edits wait), errors under fields with "⚠", checks on Save, no silent clamping,
disabled with a reason when the home can't be reached.
**Taken**: as recommended.

**Q41: Field words.**
**Recommended**: no "fps", "(s, 0 = none)", "(the agent)". "Quality" with "High (1080p)" /
"Medium (720p)" / "Low (480p)"; "Frames per second"; "Keep before movement" / "Keep after
movement" with the unit "seconds"; "Between videos" as choices ("A picture every [60] seconds",
"Nothing"); "Where to keep its video" as "Same as the home" or "Choose for this camera".
**Taken**: as recommended.

**Q42: Settings the form can't show (F-020).**
**Recommended**: Save sends back unchanged what the person didn't touch: a camera on continuous
low-quality video between videos shows a third, checked choice "Low-quality video" and keeps it;
a height outside the list shows as "<n>p (current)". Audio (not in the form) is kept, as today.
**Taken**: as recommended.

**Q43: Remove camera (F-010).**
**Recommended**: a separate "Remove this camera" section at the bottom of the settings screen; the
overview's confirm pattern: "Remove Desk? …" + "Remove" (danger) + "Cancel", focus on Cancel,
"Removing…", errors in place. After success, back to the overview with a notice "Desk was removed."
and focus on the first card. The Retired hint is written to steer people who only want to stop
counting it as offline.
**Taken**: as recommended.

## Round 10: roles, access, keyboard

**Q44: Viewer on the home Wi-Fi.**
**Recommended**: same view without "Settings" and without "Delete" (hidden, not disabled, as the
overview). Save and Share stay (spec Q5).
**Taken**: as recommended.

**Q45: "Owner log in" inside the view (F-012).**
**Recommended**: the log-in panel belongs to the frame, not the hidden overview: it opens at the
top of whatever screen shows. After logging in, Delete and Settings appear in place. After an
outside Log out, the login screen replaces the page (as on the overview) and the address goes back
to `/watch`.
**Taken**: as recommended.

**Q46: Focus, title, announcements (F-013, F-003).**
**Recommended**: on open, focus the h1 (`tabindex="-1"`), `document.title` "Desk · homecam"; on
back, focus the card (as today). The frame's two live regions (polite, assertive) carry the view's
messages: "Live video from Desk.", "Playing the 15:02 video.", "Deleted the 15:02 video.", errors.
Each message is set once.
**Taken**: as recommended.

**Q47: Keyboard.**
**Recommended**: Tab order follows the page; the hour bar is one tab stop with arrow keys; Escape
closes the innermost confirm. No global shortcuts (they collide with the video's own keys).
**Taken**: as recommended.

## Frontier

Empty. Every F-item is placed:

| F | Where | |
|---|---|---|
| F-001 | Interaction §3 (live toggle) | fixed |
| F-002 | Blueprint §4, Playbook §1 | fixed |
| F-003 | Interaction §9 (messages), Playbook §1, §4 | fixed: the whisper line is gone |
| F-004 | Interaction §5, Blueprint §7 | fixed |
| F-005 | Interaction §4 (time offset), IA §2 | fixed |
| F-006 | Interaction §8 | fixed |
| F-007 | Interaction §6, Blueprint §5 | fixed |
| F-008 | Blueprint §5-6, Interaction §6-7 | fixed |
| F-009 | Interaction §10, Blueprint §9 | fixed |
| F-010 | Interaction §10.5 | fixed |
| F-011 | Playbook §5 | fixed |
| F-012 | Interaction §12 | fixed (frame change) |
| F-013 | Interaction §1, §13 | fixed |
| F-014 | this file Q31, Playbook §3 | partly: the page shows no second count; the count inside the picture needs a backend change, not asked |
| F-015 | Blueprint §7, Playbook §4 | fixed |
| F-016 | Blueprint §2, §10 | fixed |
| F-017 | Blueprint §7 | fixed (page-only, uses the stored boxes) |
| F-018 | Interaction §5 | fixed |
| F-019 | Playbook §2 | fixed |
| F-020 | Interaction §10.3 | fixed (page-only) |
| F-021 | Interaction §5 | fixed |

**Needs a backend change:** none required. Optional: the build time in the summary picture (F-014).
**To check while building** (unknown from the inputs, not code-read): whether a removed camera's
videos can still be opened in the viewer (decides one sentence in the Remove confirm, IA §2), and
whether a camera that was offline gets saved settings when it reconnects (decides the "✓ Saved."
text for an offline camera). Both have a fallback string in IA §2.
