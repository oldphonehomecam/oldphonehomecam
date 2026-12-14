# Home overview: design decisions (round 1, 2026-12-13)

Method: designer-cognitive skill, six phases. Inputs only: the baseline screenshots
(`shots/baseline/home-*.png`, `evidence/*.png`), `ux-spec.md` (friction F-001..F-020), README,
ARCHITECTURE intro, QA-SPECS E/F/G, and the goal below. No source code was read.

**Goal.** In two seconds, a family member on a phone knows whether the home is OK and gets into
the camera they want with one tap. Owner jobs (approve a new camera, where video is kept, health
details) stay reachable but out of the way, and every state (home computer offline, nothing yet,
errors, waiting cameras) says plainly what is going on and what to do.

The user was away. Each round below lists the questions, the recommended answer, and the answer
taken (always the recommendation). Rounds were worked until no open decision was left.
Where a round quotes copy, the exact strings in the four handoff files are the ones to build.

---

## Phase 1: audit of the screen as it is

- **Scan path.** A phone reader goes top-down (F-pattern on a single column): "Watch" →
  "through the server" → "Test home" → "Health: 1 thing to check" → owner box → "Video kept…" →
  cards. Four of the first six lines are not about the home being OK or about a camera. The first
  card starts about 395 px down (folded) and 1,120 px down (open) on a 390 px phone (F-013).
- **Where people pause.** "through the server" / "(from the agent)" (plumbing, F-014); "Owner"
  (what does it unlock? F-011); "Health: 1 thing to check" (what thing? must open it); Health's
  tables ("Agent", "keeps 92.9 GB free", raw URLs, F-015); "0 = until the disk is nearly full"
  (F-017).
- **UI debt.** The new-camera box is a bordered box dropped between two folds, with a 40 px accent
  button beside a 27 px muted one (F-012); "tick at least one place" uses the hint style (F-003);
  a red "connecting…" on every normal start (F-014); a black "no picture yet" block that stands
  for three different things (F-008).
- **System model vs. mental model.** The page is laid out like the data: page connection → list
  of homes → per home the Health record, the pending set, the Keep record, the camera list. A
  family member's model is "is everything OK? → tap the kitchen". The owner's model adds "a new
  camera wants in" and "where does my video go", which are occasional jobs, not the reason to open
  the page.

## Phase 2: jobs on this screen

| Level | Job | Today | Target |
|---|---|---|---|
| L1 | Open the camera I want | cards, last on the page | cards right under the status, the visual anchor |
| L1 | Know the home is OK | folded "Health: …" link | one status card under the home name: a dot, one plain sentence, freshness |
| L2 | See why it is not OK and what to do | inside the Health fold, raw | the status card's details: problems first, each with what to do |
| L2 | Let a camera I just set up join (owner) | box above cards | a waiting card in the grid plus a one-line notice for the owner |
| L3 | Picture of each camera and how recent | picture only | picture plus an age badge when older than 10 min |
| L3 | How I'm connected, disks, addresses | Health tables, connection line | "More details" inside the status card |
| L4 | Where video is kept and for how long (owner) | fold above cards | "Home settings" section below the cards |
| L4 | Log in / out as the owner | "Owner" fold, no log out | top bar right: "Owner log in" / "Owner · Log out" |
| L4 | Remove a camera that asked to join | one-click muted button | two-step inline confirm |

---

## Round 1: what the screen is for, and its frame

Frontier: decisions with no prerequisites.

**Q1: The single primary intent.** Is the page a status dashboard (Health first, cameras as a
footer) or a camera picker with a status headline?
**Recommended**: a camera picker with a status headline. The goal's two-second job is "OK? then
tap a camera"; the status must be readable in one line, and the cards are the main targets
(Fitts: large, near the thumb, early in the scan). Health detail is L2, owner panels L4.
**Taken**: as recommended.

**Q2: Page title.** Keep "Watch" plus the connection line, or title the page with the home?
**Recommended**: the home's name is the h1 (one home is the normal case); "Watch" and the
transport line go. With several homes, h1 "Your homes" and each home's name becomes an h2. The
name is what a family member recognises; "through the server" is plumbing (F-014). The
connection mode moves into the status details.
**Taken**: as recommended.

**Q3: Where the "is it OK?" answer lives.** A link-style fold ("Health: 1 thing to check"), a
colored banner, or a status card?
**Recommended**: a status card right under the home name: a dot, a headline in words ("All good",
"Garage is offline", "3 things to check", "The home is offline"), and a second line with
freshness ("2 cameras online · checked 1 min ago"). It is Health's summary promoted, the same
data. The whole card toggles the details. A card reads as "state", not as a link; the headline
names the problem so most people never need to open it.
**Taken**: as recommended.

**Q4: Order of the zones.** Which order top to bottom?
**Recommended**: home name → status card → (owner only, when cameras wait) one-line notice →
camera grid → "Home settings" (owner only). Owner jobs below the cameras fixes F-013 (first card
at about 200 px on a phone instead of 395 px). The waiting notice is the one owner item allowed
above the cards because it is time-bound (someone is standing next to a new camera) and takes one
line.
**Taken**: as recommended.

**Q5: Shared visual rules.** Keep browser defaults, or set a small token system now?
**Recommended**: set it now in `docs/design/SYSTEM.md`: color tokens for light and dark with
computed contrast, a four-step type scale on system fonts, a 4 px spacing scale, three radii, four
button kinds, 44 px touch targets, status = dot plus words, one focus ring. Every later screen
reuses it, and it fixes the dark-mode contrast of F-018 at the root (today dark mode reuses light
colors).
**Taken**: as recommended.

## Round 2: the big placements (depend on round 1)

**Q6: Health details: inline under the status card, or a screen of their own?**
**Recommended**: inline, under the status card, opened by tapping the card. It answers "why?"
right where the question rises (proximity), it is read-only and short once rewritten, and it
needs no new route. Content order: problems, each with what to do; then a "More details" fold
with the home computer, server link, space, address, connection, and a per-camera list. Tables
become stacked rows that fit 390 px.
**Taken**: as recommended.

**Q7: Waiting cameras: the separate box, or cards in the grid?**
**Recommended**: a waiting camera is a card in the grid, placed after the approved cameras, with
a dashed border, a "Waiting to join" badge, and no picture. The owner sees Approve and Remove in
the card; everyone else sees "Waiting for the owner to approve" (fixes F-010: a family member who
just set one up sees it). For the owner, a one-line notice above the grid says "Porch wants to
join." with a "Review" button that scrolls to the card. Cameras stay together (Gestalt
similarity); "No cameras yet" can't show next to waiting cameras (F-016). Waiting cards go last so
the order people know (online first) doesn't shift for a day.
**Taken**: as recommended.

**Q8: Where Video kept lives.**
**Recommended**: in a "Home settings" section after the cards, owner only, as one fold row
"Video kept" whose closed state shows the **saved** setting in two lines (places, then how long).
It is a rare L4 job; below the cards keeps it reachable in one scroll without pushing the cameras
down.
**Taken**: as recommended.

**Q9: Owner log in / log out.**
**Recommended**: the top bar's right side, the usual place for "who am I". On the home Wi-Fi a
viewer sees a quiet "Owner log in" button that opens a small inline panel under the top bar with
one line saying what the owner can do. A logged-in owner sees "Owner" (muted) and a quiet
"Log out". Outside, logged out, the login screen (03-login) replaces the page; nothing here.
Fixes F-011.
**Taken**: as recommended.

**Q10: How connection shows.**
**Recommended**: nothing when all is well. The banner slot under the top bar appears only when
the page is not connected ("Connection lost. Reconnecting…", "The home computer isn't answering.
Trying again…"), with what to do. "Connecting…" on a normal start is muted text next to a
skeleton, never red. The mode ("Watching through the server" / "Watching on the home Wi-Fi")
moves to More details. Fixes F-014.
**Taken**: as recommended.

**Q11: Card grid density on a phone.**
**Recommended**: two columns on a phone (`repeat(auto-fit, minmax(10.5rem, 1fr))`, about 171 px
wide each at 390 px), so four cameras fit on one screen with the status; one camera alone takes
the full width. From 40rem up: `repeat(auto-fill, minmax(16rem, 1fr))`, three columns at 1280 px.
Recognition of a known room at 171 × 96 px is easy; seeing all cameras at once beats big
pictures for "the one I want" (less scrolling, Fitts distance).
**Taken**: as recommended.

## Round 3: inside each zone (depend on round 2)

**Q12: What a camera card says.**
**Recommended**: picture (16:9) → name (one line, ellipsis) → status line with dot and words:
"Online" or "Offline · seen 3 h ago". When the newest picture is older than 10 minutes, a badge
on the picture says its age ("3 h ago"). The picture area has three distinct looks: loading
(skeleton, no text), "No picture today" (none in the last 24 h but the camera has sent before),
"No picture yet" (never). Accessible name "Desk, online" / "Garage, offline, seen 3 h ago".
Fixes F-008, F-009.
**Taken**: as recommended.

**Q13: What the page shows while it can't reach the home (F-004).**
**Recommended**: keep the last list and pictures (useful, and blanking would flash), but mark it
stale: every dot becomes the "unknown" ring, every card's status reads "Not known right now",
the status card headline becomes "Not connected" with "Showing what we saw at 14:02.", and the
banner says what is happening. Owner actions are disabled with the reason shown.
**Taken**: as recommended.

**Q14: The home computer offline, seen from outside (F-005).**
**Recommended**: one headline, "The home is offline", in danger color, with "Last heard 14:02
(12 min ago). Cameras will show again when it's back." Camera-offline problems caused by it are
not listed separately (the count stays honest: one cause). In More details everything from the
home's last report sits under a heading "Last report from home: 14:02", so nothing reads as
current. Cards read "Offline" (the server forces it); they still open, since video kept on the
server plays. Approve and Video kept Save are disabled with "The home is offline. You can do
this when it's back."
**Taken**: as recommended.

**Q15: Approve and Remove mechanics (F-012).**
**Recommended**: Approve is primary, Remove is danger-secondary, same height (44 px on touch).
Approve shows "Approving…" then the card turns into a normal camera card with "✓ Added." for 4 s.
Remove asks inside the card: "Remove Porch? It can ask to join again." with "Remove" (danger) and
"Cancel" (quiet), matching the two-step "Remove camera" in camera settings. Errors stay in the
card in danger text. The card also shows "Connected now" or "Last seen 5 min ago" to help tell a
device the owner knows from a stranger's; the notice says "Only approve a camera you just set
up."
**Taken**: as recommended.

**Q16: The Video kept form (F-001, F-002, F-003, F-017).**
**Recommended**:
- Each place is a checkbox row with its own limit right under it, shown only when ticked
  (proximity): "Keep for [ ] days" with "no limit" placeholder; empty means "until space runs
  low" (saved as 0, same data). The camera row also has "Use at most [8] GB on each camera".
- The closed row shows the **saved** setting only. Unsaved edits keep a "Not saved" badge on the
  row, so a closed panel never lies.
- Save keeps the panel open, shows "Saving…", then "✓ Saved." for 4 s; the summary updates. A
  list refresh must not close the panel or drop edits.
- Nothing ticked: "⚠ Pick at least one place." in danger, under the "Where" group, focus to the
  first checkbox.
- A stricter day limit shows a warning before saving: "Saving deletes video older than 7 days at
  home." (QA-SPECS C4: lower limits delete video.)
- A quiet "Cancel" (only when something changed) puts the saved values back.
**Taken**: as recommended.

**Q17: Health freshness (F-006).**
**Recommended**: the status card always shows "checked <ago>" and the page reloads Health every
60 s while visible and on every open (the home reports once a minute, so 60 s matches), and
right after a reconnect.
**Taken**: as recommended.

## Round 4: extremes and loose ends (depend on round 3)

**Q18: Empty states.**
**Recommended**:
- No cameras at all: panel "No cameras yet" + "Turn an old phone or laptop into a camera: open
  this app on it, at home, and choose “Use this device as a camera”." + secondary button "Use
  this device as a camera" (to `/camera`).
- Only waiting cameras: no empty panel; the waiting cards show (F-016).
- No home on the server account: panel "No home linked yet" + "Install the homecam program on a
  computer at home and link it to this server. Its cameras will show here."
**Taken**: as recommended.

**Q19: Coming back from a camera (F-019, F-007).**
**Recommended**: remember the scroll position and the opened card when a camera opens; on back,
restore both (focus on the card that was opened) and re-read the camera list at once, so a rename
made in camera settings shows immediately. Names update on every refresh without rebuilding the
section.
**Taken**: as recommended.

**Q20: Log out from outside needs the server to clear its cookie. Include it?**
**Recommended**: yes. On the home Wi-Fi, Log out forgets this browser's owner key. Outside, it
calls a small server endpoint that clears the login cookie (one handler; no data model change),
then shows the login screen. Without it an owner can't leave a shared or borrowed phone logged in
for 30 days safely.
**Taken**: as recommended.

**Q21: The LAN login error (F-020).**
**Recommended**: keep the home computer's single answer (no change there) and word it to cover
both causes: "⚠ That password didn't work. After 5 wrong tries, wait a few minutes before trying
again." Busy label "Logging in…".
**Taken**: as recommended.

**Q22: Several homes on one server account.**
**Recommended**: the same block per home, stacked, with h1 "Your homes" and each home's name as
an h2 with 48 px between homes. No tabs or switcher now (one home is the normal case; ux-spec
open question 2).
**Taken**: as recommended.

**Q23: Accessibility floor (F-018).**
**Recommended**: one polite live region for status changes (connection, "Saved", approvals), one
assertive for errors; every input labelled; status never by color only; contrast from SYSTEM.md
in both modes; 44 px targets on touch; focus moves named for each action.
**Taken**: as recommended.

## Round 5: frontier check

**Q24: Desktop: one column or a side column for owner things?**
**Recommended**: one column at every width, the grid widening to three columns. A side column
would split the order learned on the phone and give L4 items prime space. Health details and the
Video kept form cap at `40rem` wide for reading.
**Taken**: as recommended.

**Q25: Motion.**
**Recommended**: none beyond the skeleton pulse; folds open without animation. Off under
reduced motion.
**Taken**: as recommended.

No open decision is left. Everything above is specified in the four handoff files.

---

## Friction coverage

| Item | Status | Where |
|---|---|---|
| F-001 save closes panel, note lost | Addressed | Interaction §6, Playbook §5 |
| F-002 summary follows unsaved ticks | Addressed | Interaction §6 ("Not saved" badge, summary from saved values) |
| F-003 "tick at least one place" looks like a hint | Addressed | Interaction §6, Playbook §5 |
| F-004 stale list while agent unreachable | Addressed | Playbook §2 (stale mode) |
| F-005 offline home mixes last report and now | Addressed | Playbook §3 row 4, Blueprint §4 |
| F-006 Health summary age unknown | Addressed | Blueprint §4 and Playbook §3 ("checked …"), Interaction §2 (60 s reload) |
| F-007 rename not shown | Addressed | Interaction §2 (update in place) and §8 (re-read on return) |
| F-008 one look for loading / none / old | Addressed | Blueprint §6, Playbook §4 |
| F-009 online by color only | Addressed | Blueprint §6 |
| F-010 waiting cameras hidden from viewers | Addressed | Blueprint §6, IA §4 |
| F-011 "Owner" fold unclear, no log out | Addressed | Blueprint §3, Interaction §7 |
| F-012 waiting camera identity, one-click Remove, button sizes | Addressed for buttons and Remove; identity partly (seen time and a warning only, the data has no device details) | Interaction §5 |
| F-013 owner panels above cards | Addressed | Blueprint §1 |
| F-014 transport words, red "connecting…" | Addressed | Blueprint §3, Playbook §1 |
| F-015 system words and raw values in Health | Addressed | Blueprint §4, IA §2 and §5 |
| F-016 "No cameras yet" next to waiting cameras | Addressed | Playbook §6 |
| F-017 day limits and the meaning of 0 | Addressed | Interaction §6 |
| F-018 no live regions, low contrast, small Remove | Addressed | SYSTEM.md, Interaction §10 |
| F-019 scroll after return | Addressed | Interaction §8 |
| F-020 one message for three login failures | Addressed in wording only; the home computer still gives one answer (telling them apart needs a change in the agent, not worth it for a rare case) | Interaction §7 |

Left out: nothing fully. Partial: F-012 (no device identity beyond name and seen time: not in the
data model) and F-020 (wording covers the causes; the answer itself is unchanged).
