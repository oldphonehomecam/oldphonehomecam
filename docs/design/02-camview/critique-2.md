# Camera view: critique 2 (build v2)

Critic: step 4 of the design loop, second round, 2026-12-14. Lens: designer-cognitive, used as an
audit only. Inputs: the four handoff files (as updated after critique 1), decisions.md, SYSTEM.md,
critique-1.md, and build v2 (commit bbad7c0) on the test home, driven with puppeteer. No source
code was read. Screenshots: `/tmp/claude-1000/s/404581130177/scratchpad/design/shots/02-camview-critic2/`;
the ones that show issues are copied to `evidence/critic2-*.jpg`.

This round ran critique 1's four passes again (phone 390 and 320, desktop, light and dark, owner
outside, viewer on the home Wi-Fi, settings). It also reached states critique 1 couldn't:
- a browser in another time zone;
- reduced motion;
- 200% text;
- the connection lost and back (the page's socket closed from inside the page, and new sockets
  refused for a while);
- the live watchdog;
- Desk going offline while watched live (its feeder stopped), which made a real cut-short video;
- Desk coming back.

## Verdict

**All ten issues from critique 1 are fixed, but one new issue is relevant: an intermittent crash
(C2-11).** The other new findings are Minor or Nit.

Critique 1's fixes, re-checked:
- C2-01: on finished videos the red Delete sits 54 px under the first Delete, and on the real
  cut-short video it sits under the explaining line.
- C2-02: the title held through every pass, settings included.
- C2-03: the page is 320 px wide at 320 px.
- C2-04: the place checkboxes are `aria-invalid` and point to "⚠ Pick at least one place.".
- C2-05: on a phone on its side the stage is 508 × 286, and with the now bar it fits under the top
  bar.
- C2-06: the "homecam" link is 44 px tall.
- C2-07: lengths stay on one line.
- C2-08: "Desk is offline" shows under the time while a cut-short video plays.
- C2-10: no `play()` errors appeared.

New states that work as the spec says:
- **Time zone:** "Times are home time." shows, and times stay in home time (11:37 while the
  browser's clock read 09:37).
- **Reduced motion:** an hour jump is instant, and the skeleton doesn't pulse.
- **Live watchdog:** "Live stopped" / "No video from Desk for 8 seconds." / Try again, announced
  assertively.
- **Lost connection:**
  - header "Not known right now";
  - stage "Live stopped" / "The connection was lost. Live starts again when it's back.";
  - now bar "Not connected", with the toggle disabled;
  - drawer line "You can do this when the connection is back." with its buttons disabled;
  - settings Save and Remove disabled, each with its line;
  - live came back by itself after the reconnect.
- **Camera offline while live:** "Desk is offline" / "Seen just now. Its videos below still
  play.", the header turns offline, the toggle is disabled, and the recording row turns
  "Cut short" with the right drawer.
- **Video controls:** none on live; native controls from 0:00 on past videos and the day summary.

## Issues

### C2-11 · Major · An intermittent crash leaves the page dead until it is reloaded
- **Seen:** once, in the desktop settings pass. Its steps: open Desk, the previous day, Settings,
  several failed Saves and Cancels, the Remove confirm and Escape, back, "‹ Cameras", open
  Garage. The console showed a panic, "Tried to access a reactive value that has already been
  disposed." (reactive_graph `traits.rs:361`), then "unreachable". After a panic like this the
  app's code no longer runs: buttons do nothing and nothing updates. Over seven later attempts it
  didn't happen again:
  - the same pass, three times;
  - the same steps one by one, with a check after each;
  - closing the view at 50 ms to 4 s after opening it, after a day change, and right after coming
    back from settings while live was connecting.

  The stack starts in a JS-to-Rust closure, so a browser callback (a timer, an observer, an event
  listener, or the end of an async task) ran after part of the view was disposed.
- **Breaks:** the goal (the page must keep working, and a family member won't know to reload) and
  Playbook §5 (every state says what is going on). A dead page shows old data as if it were live.
- **Change:** in every callback that can outlive the view (the 20 s timers, the 30 s ticker, the
  Resize/IntersectionObserver callbacks, the window listeners, the live and video loading tasks,
  the settings save), read signals with the `try_` forms, or stop the callback before the view's
  signals are disposed. Then run critique 1's desktop pass in a loop (20 times) with the console
  watched, as the check.

### C2-12 · Minor · Live takes over a video the person picked during a connection loss
- **Seen:** live was on, then the connection was lost, then I picked the 11:39 video. The stage
  said "Not connected" / "The video plays again when the connection is back." and the now bar
  said "Today, 11:39" / "Not connected". When the connection came back, live started instead and
  the row was no longer selected.
- **Breaks:** the stage's own promise (Playbook §1, past-video errors: "it retries by itself
  then"), and the person's choice. Interaction §3.4's "connection back after a loss while live"
  should stop applying once the person picks something else.
- **Change:** picking a row or the summary (and "Stop live") forgets that live was on. When the
  connection comes back, the stage retries what it shows.

### C2-13 · Minor (spec gap) · An old video still reads "Recording now" after the camera comes back
- **Seen:** Desk's camera was stopped mid-recording, then started again. The 11:45:12 video still
  reads "Recording now" (with "You can save it when it's done recording." in its drawer), even
  after a reload. A newer 11:45:58 video sits above it, already finished. A camera records one
  video at a time, so the older one can't be recording. (An earlier one, 11:44, was later closed
  by the home and became "7 s of movement".)
- **Breaks:** the rows say what is true (SYSTEM §11). This follows Playbook §4 ("open, camera
  online" = still recording), so the gap is in the spec.
- **Change (spec, then build):** in Playbook §4 and Interaction §8, only a camera's newest video
  can be "Recording now". An older open video reads "Cut short" (drawer: "This video was cut short
  when <name> stopped recording, so it can't be saved.").

### C2-14 · Minor (shared frame) · At 200% text the top bar doesn't fit
- **Seen:** `evidence/critic2-zoom200-top.jpg`. With text at 200% on a 390 px phone, the top bar
  keeps one 52 px row, so "Log out" is cut ("Log ou"). The page becomes 418 px wide and scrolls
  sideways.
- **Breaks:** SYSTEM §9; WCAG 1.4.4 (text resize) and 1.4.10 (reflow). The overview (01-home) has
  the same frame.
- **Change:** `.topbar` gets `height: auto; min-height: 52px`, and its row gets `flex-wrap: wrap`,
  so the owner control drops under "homecam" when it doesn't fit.

### C2-15 · Nit · At 200% text the now bar cuts the video's length, and the hour labels overlap
- **Seen:** `evidence/critic2-zoom200-top.jpg`.
  - The now bar shows "Today, / 11:37 · …": the toggle keeps half the width and the 2-line clamp
    cuts "still recording".
  - The hour labels row ("00 06 12 18") is 18 px tall in px, so the 28 px labels overlap the
    bar's baseline.
  - The day bar's three buttons stack on three lines, because the label's `min-width: 10rem`
    doubles.
- **Change:**
  - Now bar: `flex-wrap: wrap`, so the toggle moves under the text when the text would be cut.
  - Labels row: give it a `min-height` in rem.
  - Day bar label: `min-width: min(10rem, 100% - 2 * var(--tap) - 2 * var(--sp-2))`.

### C2-16 · Nit (shared frame) · The banner shows a raw technical reason
- **Seen:** `evidence/critic2-lost-4s.jpg`. While disconnected, the banner's second line reads
  "Check your internet. (the server refused the connection (log in again?))". The reason here
  came from my simulated drop, but whatever reason reaches the banner is shown raw, with nested
  brackets and a question.
- **Breaks:** SYSTEM §11 (plain words, no jargon; "say what happened, then what to do").
- **Change:** map the reasons to plain lines (Taxonomy §5), and drop the bracketed reason. If the
  server refused because the login ended, show the owner-login banner (01-home) instead.

## Not checked

A real network loss (simulated here by closing the page's socket), the home offline from outside,
a camera removed elsewhere, "Desk is back online" on the stage (a video was playing when Desk came
back), "Desk didn't start live video" (20 s), past-video load errors, Share, the date picker
itself, midnight while on today, a 65-character name, and Safari on iPhone.

## What works well

- Every critique 1 fix held, with no regressions in the four passes.
- The hard states read clearly. A lost connection, a quiet live feed and a camera going offline
  each get one message on the stage, one line in the now bar, a disabled toggle with its reason,
  and the right announcement. None of them pretends to be live.
- The new reason line under a past video ("Desk is offline") makes a disabled "Watch live" make
  sense right where it is.
- A real cut-short video showed the intended drawer, and the confirm sat clear of the first Delete.

Setting check: nothing was saved, deleted or removed. Desk's feeder was stopped twice, which made
Desk offline for about 15 s around 11:44 and left the 11:44 and 11:45:12 videos described in
C2-13. The feeder was stopped again at the end, as it was before this round.

RELEVANT ISSUES: yes

## After the critique (build v3, 2026-12-14)

All six issues were fixed and re-checked on the test home:
- C2-11: every callback that can run after the view (or its settings screen) has closed now checks
  that the view is still there before touching its state. Critique 1's desktop settings pass ran 20
  times in a row with the console watched: no panic, no page error.
- C2-12: picking a video, the summary or "Stop live" forgets "was live". Re-checked: live on,
  connection lost, the 11:46 video picked; when the connection came back the 11:46 video played
  and live stayed off.
- C2-13: only the camera's newest video can be "Recording now". The 11:45:12 video now reads
  "Cut short", with "This video was cut short when Desk stopped recording, so it can't be saved."
  Playbook §4, Interaction §3.4, the Blueprint's drawer table and decisions Q28 are updated.
- C2-14, C2-15: at 200% text on a 390 px phone the page stays 390 px wide, the owner controls wrap
  under "homecam", "Watch live" drops under the time line, the day bar keeps one row, and the hour
  labels clear the bars.
- C2-16: the banner reads "Check your internet. This page updates by itself."; the reason goes to
  the console. The overview's Playbook says the same.
