# Home overview: critique 1 (build v1)

Critic: step 4 of the design loop, 2026-12-13. Lens: designer-cognitive (6 phases, 5 rules), used
as an audit only. Inputs: the four handoff files, decisions.md, SYSTEM.md, the v1 screenshots
(`shots/01-home-v1`, `-dark`, `-states`) and the live test home driven with puppeteer. No source
code was read. Fresh screenshots: `/tmp/claude-1000/s/404581130177/scratchpad/design/shots/01-home-critic1/`
(paths below are relative to `/tmp/claude-1000/s/404581130177/scratchpad/design/shots/`).

## Verdict

**The build meets the spec and the goal.** On a 390 px phone the reader goes home name → one
status sentence ("Garage is offline", warn dot, "Seen 1 h ago · checked just now") → camera cards.
The first card starts at 310 px (spec about 286; the notice is 88 px instead of 64 because its
second line wraps), so the two-second "is it OK, tap the camera" job works. Owner jobs sit in the
right places: the notice above the grid only while cameras wait, Home settings below the cards,
and log in / log out in the top bar. Every state I could reach says what is going on and what to do,
in the spec's words: skeleton, "Connecting…" after 1 s, first-connect failure, connection lost,
stale mode, "Connected again.", the owner login ending, a wrong password, the Remove confirm,
Video kept dirty / stricter-limit warning / nothing ticked / bad number / saved, and viewer vs
owner. Focus order follows Interaction §9 exactly, and the focus moves the spec asks for all
happen (Review → Approve, Remove → Cancel, Escape → Remove, LAN login → h1, back from a camera →
that card with scroll restored). Light and dark both hold up.

The issues below are Minor or Nit: polish and a few spec gaps. None blocks the goal.

## Issues

### C1-01 · Minor · "✓ Saved." stays next to a "Not saved" badge
- **Seen:** open Video kept, press Save, then edit a day field within 4 s. The row shows the
  "Not saved" badge while "✓ Saved." still shows beside the buttons. The same happens with an
  error: `01-home-v1-states/keep-none-desktop.png` shows "⚠ Pick at least one place." and
  "✓ Saved." together.
- **Breaks:** Interaction §6 (Save success: the done note says the saved state). The page shows two
  answers that contradict each other, so it is no longer saying plainly what is going on
  (Phase 5, error state).
- **Change:** hide the "✓ Saved." note at once on any edit in the form, on Cancel, and when a
  check error shows. Leave the 4 s timer as it is otherwise.

### C1-02 · Minor · Approved cards stretch to the waiting card's height on desktop
- **Seen:** `01-home-v1/home-desktop.png`, `01-home-critic1/focus-card-light-desktop.png`. In a
  row that also has a waiting card, Desk and Garage are 327 px tall with about 80 px of empty
  white under "Online". It looks as if a line is missing.
- **Breaks:** Rule 3 (the layout should show how the data ranks). The extra height adds weight to
  nothing. Blueprint §8 draws the approved cards shorter than the waiting card.
- **Change:** `align-items: start` on the camera grid (or `align-self: start` on `.cam`), so each
  card is only as tall as its content.

### C1-03 · Minor · Card names cut off with no `title`
- **Seen:** `01-home-critic1/long-names-mobile.png`. A 65-character name shows as "Back garden ca…".
  The name element has no `title` attribute. The accessible name is full, so screen readers are
  fine.
- **Breaks:** Blueprint §6 ("one line, ellipsis, `title` = full name"), Playbook §8, SYSTEM §11.
- **Change:** add `title="<full name>"` to the card's name element, and to the name on waiting
  cards.

### C1-04 · Minor · "homecam" link is 26 px tall on touch
- **Seen:** on the 390 px phone with a coarse pointer, the top-bar "homecam" link measures 84 × 26
  px. Every other target measures 44 px.
- **Breaks:** SYSTEM §3 ("every button, link-button … at least `--tap`"); Fitts.
- **Change:** `min-height: var(--tap); display: inline-flex; align-items: center` on the top-bar
  home link (the 52 px bar has room for it).

### C1-05 · Minor · The two "Keep for" fields have the same accessible name
- **Seen:** in the Video kept form the day fields are both labelled just "Keep for". The unit
  ("days") and the place (home / server) are not part of the name, so a screen reader hears "Keep
  for, edit text" twice. Their `aria-describedby` points only to the error id, not to the place
  hint.
- **Breaks:** Interaction §10 ("every input has a `<label>`; hints and errors via
  `aria-describedby`"); SYSTEM §5. The label exists but doesn't say which field this is.
- **Change:** give each field the accessible name "Keep for (days) at home" / "… on the server" /
  "… on each camera", for example with `aria-label`, or with a visually hidden span inside the
  label. Keep the visible text "Keep for". For the GB field, use "Use at most (GB) on each camera".

### C1-06 · Minor · "Connected again." is not in the polite live region
- **Seen:** drop the socket, then let it reconnect. The banner shows "Connected again." for 3 s,
  but the page's polite region (`.sr`) still holds the old "Logged in as the owner.". A banner
  that is added to the page with `role="status"` is often not read out, because many screen
  readers only announce changes to a live region that was already there.
- **Breaks:** Interaction §10 (polite region announces "connection back").
- **Change:** also write "Connected again." into the polite region when the connection comes
  back, and write "Connection lost. Reconnecting…" there when it drops. The danger banner's text
  goes to the assertive region.

### C1-07 · Minor (spec gap) · When the phone itself is offline, the banner blames the home computer
- **Seen:** with the browser's network turned off (Wi-Fi gone), the banner says at once "The home
  computer isn't answering. Trying again… Check that it's on." It skips the "Connection lost"
  step, because the first retry fails right away. The home computer is fine. The phone is the
  problem.
- **Breaks:** the goal ("every state says plainly what is going on and what to do") and
  SYSTEM §11 ("say what happened, then what to do"). This copy follows the playbook, so the gap is
  in the spec, not the build.
- **Change:** in Playbook §1, add a row that comes before the others: when `navigator.onLine` is
  false, show a warn banner: "This phone is offline." with line 2 "Check its Wi-Fi or mobile data.
  This page updates by itself." Use "This device is offline." if the device type can't be told.
  Clear it on the `online` event.

### C1-08 · Minor (spec-level) · On a phone, the waiting cards' blue Approve buttons outweigh the cameras
- **Seen:** `01-home-v1/home-mobile.png`. With two cameras waiting, the heaviest things on the
  first screen are two full-width primary-filled Approve buttons and two red-outlined Remove
  buttons. The notice right above them already says the same thing.
- **Breaks:** Phase 3 (a primary fill is the heaviest look, kept for L1); the goal's "owner jobs
  reachable but out of the way". It is time-bound and owner-only, which is why this is Minor.
- **Change (optional, next spec round):** keep the notice as the one strong cue. On waiting
  cards, make Approve secondary until the owner taps Review, or keep it primary only when a single
  camera waits. If kept as built, record the trade-off in decisions.md.

### C1-09 · Nit · The notice wraps to three lines on a 390 px phone
- **Seen:** `01-home-v1/home-mobile.png`: "Only approve a camera you just set / up." leaves "up."
  alone on a line, and the notice is 88 px tall against the spec's ~64.
- **Change:** `text-wrap: pretty` on the notice text. If it still wraps, reduce the Review
  button's side padding to `--sp-3` inside the notice.

### C1-10 · Nit · The ▾ / ▴ glyph is part of the status card's accessible name
- **Seen:** the status card's accessible name is "Garage is offline Seen 1 h ago · checked just
  now Details ▾", so some screen readers say "down-pointing small triangle". The spec asks for
  "Garage is offline. Seen 3 h ago, checked 1 min ago. Details".
- **Change:** wrap ▾ / ▴ in `aria-hidden="true"` in every fold header (status card, More details,
  Video kept).

### C1-11 · Nit · Card status lines wrap and make rows uneven on a phone
- **Seen:** "Offline · seen 58 min / ago" takes two lines in the 173 px card, so Garage is taller
  than Desk.
- **Change:** none required. If wanted, on cards under 12rem wide use the short form "Offline ·
  58 min ago", and keep "seen" in the accessible name.

## Not checked (couldn't reach without changing the test home)

The home offline from outside (it needs the agent stopped), no cameras, no home linked, several
homes, Health query failed, the picture age badge, Approve / Remove outcomes and their errors, a
failed save, and the outside log-out failure. These are the next critic's list once the test home
can show them.

## What works well

- A clear primary intent (Rule 1). The status sentence plus the camera grid is the whole first
  screen; plumbing is gone from the top.
- Status is always a dot plus words. The headline names the problem, so most people never open
  Details.
- Stale mode is honest: rings, "Not known right now", "Showing what we saw at 22:51", and owner
  buttons disabled with a reason on screen.
- The Video kept form fixes every friction item it targeted: it stays open after Save, shows
  "Not saved" while closed, warns before a stricter limit, and puts errors on the field with
  `aria-invalid` and focus.
- The keyboard and focus path matches the spec in every step I could test. The focus ring is
  clear on cards and buttons in light and dark.
- Back from a camera restores the scroll (207 px) and the focus on that card.
- Dark mode uses real tokens. "No picture yet" reads as empty, not as a dead camera.
- Nothing scrolls sideways at 320 px, and the notice's button drops under the text as the spec
  says.

Setting check: Video kept was saved once with no change (same values) and one edit was undone
with Cancel. At the end it reads "At home and on the server · Home: until space runs low ·
Server: until space runs low", as before. No camera was approved or removed.

RELEVANT ISSUES: no
