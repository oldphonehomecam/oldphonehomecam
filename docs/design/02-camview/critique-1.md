# Camera view: critique 1 (build v1)

Critic: step 4 of the design loop, 2026-12-14. Lens: designer-cognitive (6 phases, 5 rules), used
as an audit only. Inputs: the four handoff files, decisions.md, SYSTEM.md, and the v1 build on the
test home, driven with puppeteer (phone 390 × 844 and 320 × 640 with touch, desktop 1280 × 900,
light and dark, owner from outside, viewer on the home Wi-Fi). The Desk feeder ran during the
critique, so live video and today's videos were reachable. No source code was read. Screenshots:
`/tmp/claude-1000/s/404581130177/scratchpad/design/shots/02-camview-critic1/`; the three that
show issues are copied to `evidence/critic1-*.jpg`.

## Verdict

**The build meets most of the spec, but two issues go back to the build.** One breaks a safety
rule for something that can't be undone (C2-01). The other undoes a change the spec asked for, on
every visit longer than about 15 s (C2-02).

What holds: on a 390 px phone the reader goes name → live picture with "● Live" → "Live now" /
"Stop live" → day bar → hour bar, and the first video row starts at 614 px (spec about 601).
Live starts by itself. Stopping it dims the last frame with "Pick a video below, or watch live." A
past video plays from the row, with the badge, "Today, 11:00 · 23 s video" and the drawer. The
sticky block on the phone is exactly as specified: stage at 8 px, now bar to 261 px, hour heading
at 261 px. On desktop the left column sticks at 16 px, the list head at 0, and headings under it
at 139 px. The hour bar's taps, its keys (Home / End / arrows / Enter to the first row) and the
in-view underline all work. A tap on an empty hour goes to the nearest busy one. The 20-per-hour
cap shows "Show 30 more from 23:00". End buttons work, and so does Save video's progress then
"✓ Saved to your downloads.". Settings has its own history entry, a "Not saved" badge on the h1
and on the camera view's Settings button, edits kept across back, field checks with focus and
`aria-invalid`, Cancel, the Remove confirm with Escape, and live resuming on return. The home
Wi-Fi viewer gets no Settings and no Delete, and the log-in panel opens at the top of `main` with
focus on the password field. Dark mode holds.

## Issues

### C2-01 · Major · On a cut-short or still-recording video, a double tap on Delete deletes it
- **Seen:** `evidence/critic1-m-garage-cut-confirm.jpg`. Garage, yesterday, the 21:50 row "Cut
  short". The drawer holds a sentence ("This video was cut short when Garage went offline…", 41 px)
  and one full-width "Delete", at x 24-366, y 836-880. After a tap, the confirm sentence (46 px)
  takes the old sentence's place, and the danger "Delete" lands at x 24-197, y 842-886: almost on
  top of the first button. A second tap anywhere on the left half of the first "Delete" hits the
  danger button. The "Recording now" drawer ("You can save it when it's done recording." +
  "Delete") has the same shape. On a finished video the rule holds: the first Delete is at y 694
  and the danger Delete at y 748, under the sentence.
- **Breaks:** SYSTEM §15 ("The danger button never sits where the first button was, so a double
  tap can't confirm"), Interaction §5.4 step 1, Playbook §7 ("Double tap on Delete"). The delete
  is everywhere and can't be undone.
- **Change:** when the confirm opens, keep the drawer's explaining sentence and put the confirm
  sentence after it, then the buttons. The danger button then moves down by the sentence's
  height. Or hide the explaining sentence and put the confirm buttons in the order "Cancel",
  "Delete", so the left part of the old button holds "Cancel". Either way, check the rule in every
  drawer kind (finished, still recording, cut short) at 320 px and at 390 px: the danger button's
  box must not overlap the first "Delete" box.

### C2-02 · Major · The tab title switches back to the home's name after about 15 s
- **Seen:** open Garage (outside and on the home Wi-Fi). `document.title` is "Garage · homecam"
  at 0-12 s, then "Test home · homecam" from 15 s on, and it stays that way. The same happens with
  Desk while playing a video, and on the settings screen ("Desk settings · homecam" →
  "Test home · homecam"). The timing matches the 20 s camera-list refresh.
- **Breaks:** Interaction §1 step 3 and §10.1 step 1 (F-013): the tab, the history list, the
  phone's app switcher and a screen reader's window name all say the home, not the camera being
  watched. The spec named this fix, and it lasts only for the first refresh.
- **Change:** while the camera view or its settings screen shows, the list refresh must not set the
  title. Only the screen that shows sets it, and it sets it again when the camera's name changes
  (Interaction §8, the "camera" bullet).

### C2-03 · Minor · The page scrolls sideways on a 320 px phone
- **Seen:** `evidence/critic1-m320-yday.jpg`. On any day but today, the day bar puts "‹" (44) +
  label (160) + "›" (44) + "Today" (44) on one line. "Today" ends at 332 px, so the page is 333
  px wide in a 320 px window. "Today" shows as "Toda", and the whole page can be dragged sideways.
- **Breaks:** Playbook §7 ("320 px wide: … 'Today' wraps under it when present"), SYSTEM §3 page
  rule.
- **Change:** `flex-wrap: wrap` on the day bar, so "Today" drops to its own line when it doesn't
  fit.

### C2-04 · Minor · "Pick at least one place." is not tied to the checkbox that gets focus
- **Seen:** settings, "Choose for this camera", nothing ticked, Save. The error shows under the
  group and focus goes to "On this camera", but that checkbox has no `aria-describedby` and no
  `aria-invalid`. Only the `fieldset` points at the error. Most screen readers read a fieldset's
  description when focus enters the group from outside it, not when focus is moved into it by
  script, so the person hears "On this camera, checkbox, not checked" and not why.
- **Breaks:** SYSTEM §5 (errors tied with `aria-describedby`, `aria-invalid="true"`),
  Interaction §10.3 step 1.
- **Change:** on this error, also set `aria-describedby` (the error's id) and `aria-invalid="true"`
  on each place checkbox, and clear them with the error.

### C2-05 · Minor (spec gap) · On a phone on its side the stage is taller than the screen
- **Seen:** `evidence/critic1-m-landscape.jpg`. At 844 × 390 the stage is 812 × 457, so a third of
  the picture is always off screen. Neither the stage nor the now bar fits in one view, and the
  now bar's toggle is below the fold. This follows Blueprint §10 ("< 30rem tall: full width, no
  cap"), so the gap is in the spec.
- **Breaks:** the goal for live (Phase 1: the picture is the reason to be here) and Rule 1.
- **Change (spec, then build):** in Blueprint §10's landscape row, cap the stage at
  `width: min(100%, calc((100svh - 52px - 52px) * 16 / 9))`, centred, so stage + now bar fit
  under the top bar. Full screen stays the way to see it bigger.

### C2-06 · Minor (carried from 01-home C1-04) · "homecam" link is 26 px tall on touch
- **Seen:** the top-bar "homecam" link still measures 84 × 26 on the phone (it is the shared
  frame). It is the only target under 44 px apart from the hour columns (allowed) and the hidden
  date input (not focusable, `tabindex="-1"`, `aria-hidden`).
- **Change:** as C1-04.

### C2-07 · Nit · "31 s" breaks across lines in the now bar
- **Seen:** `evidence/critic1-m320-yday.jpg`: "Yesterday, 23:44 · 31" / "s video".
- **Change:** a no-break space between the number and its unit in every length ("31 s",
  "2 min 10 s", "7 s of movement").

### C2-08 · Nit · While an offline camera's video plays, "Watch live" is disabled with the reason only in the header
- **Seen:** `evidence/critic1-m-garage-cut-confirm.jpg`. Garage is offline. Playing its 21:50 video,
  the now bar reads "Yesterday, 21:50 · cut short" next to a faded "Watch live". The stage message
  that said "Garage is offline" is gone (a video is on the stage), so the only reason on screen is
  the header's "Offline · seen 13 h ago", 400 px above.
- **Breaks:** Interaction §2 ("A disabled toggle always has its reason on screen: the left text
  and the stage message"). The header does show the reason, which is why this is a Nit.
- **Change (optional):** give the disabled toggle `aria-describedby` pointing to the header status,
  and keep it as is visually. Or, while a past video plays on an offline camera, add
  " · Garage is offline" to the now bar's second line.

### C2-09 · Nit (spec) · The Remove wording differs between the spec files
- **Seen:** the build uses Taxonomy §75's wording ("…its videos can't be opened from here any
  more. To keep them in view, mark it Retired instead." / "Remove Desk? Its videos can't be opened
  from here after this. To come back, it has to be approved again."). Blueprint §9 and Playbook §6
  still carry "Its videos are kept." The build is right, because a removed camera's videos can't
  be opened (Interaction §8).
- **Change:** bring Blueprint §9 and Playbook §6 in line with Taxonomy §75.

### C2-10 · Nit · Uncaught "play() was interrupted by a call to pause()" in the console
- **Seen:** twice, when changing day and then picking a row quickly (dark-mode pass). Nothing
  shows on the page, and the video plays.
- **Change:** catch the `play()` promise's `AbortError` where a newer request replaces the video
  (it is the "newest request wins" path, Interaction §4 step 7), so real playback errors stay
  visible in the console.

## Not checked (couldn't reach without changing the test home)

Connection lost and back (banner, "Not connected" stage and drawer line, live resuming), the home
offline from outside, a camera removed elsewhere, a camera coming back online while open, the
live watchdog messages (20 s / 8 s), past-video load errors, Share (headless Chrome can't share
files), the date picker itself (`showPicker`), "Times are home time.", midnight while on today,
a real Save with the camera offline, an actual delete or remove, a 65-character name (saving it
would change the home), 200% text zoom, and Safari on iPhone. Whether the h1's focus ring shows on
open with a real tap (it shows when the card is clicked by script) should be checked on a phone.

## What works well

- Live is the first thing on the screen and starts by itself. A stopped or frozen picture is
  always dimmed and loses its badge, so it never passes for live.
- The now bar says what the stage shows in every state reached, and the toggle never moves.
- The hour bar shows the day's shape at once (21:00-23:00 busy, the rest empty, a "now" line on
  today), and its keyboard path is complete.
- Rows are calm: time, "7 s of movement", the movement box on the picture, seconds only when two
  rows share a minute, "No picture" when there is none, "Recording now" and "Cut short" in words.
- Actions live in one place, the selected row's drawer. The viewer simply doesn't get Delete, with
  no disabled clutter.
- The settings form fixes the old page's problems: its own screen, the badge on both h1 and
  button, checks that send nothing and land focus on the field, Cancel back to the saved values.
- Phone sticky parts and desktop columns match the blueprint to the pixel.

Setting check: settings were edited and cancelled, never saved; no video was deleted and no
camera removed. One video (Desk, today 11:00) was saved to the critic's scratch folder.

RELEVANT ISSUES: yes

## After the critique (build v2, 2026-12-14)

All ten issues were fixed and re-checked on the test home (phone 390 and 320, desktop, light and
dark):
- C2-01: the Delete confirm's danger button now starts 54 px (phone) / 44 px (desktop) below the
  first Delete in finished, still-recording and cut-short drawers, with no overlap at 320 px, 390 px
  or desktop.
- C2-02: the title holds for 24 s on the view and 22 s on settings, and comes back to the home's
  name on the overview.
- C2-03 to C2-08 and C2-10: as each issue's "Change" says. C2-05 and C2-09 also updated the
  Blueprint, Playbook and Taxonomy.

While re-checking, a script error pressed the confirm's Delete once: Garage's 21:50 cut-short
video from 13 Dec is gone from the test home. The next critic needs a new cut-short video (a camera
that goes offline while recording) to see that state.

