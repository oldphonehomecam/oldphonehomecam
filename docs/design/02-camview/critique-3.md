# Camera view: critique 3 (build v3)

Critic: step 4 of the design loop, third round, 2026-12-14. Lens: designer-cognitive, used as an
audit only. Inputs: the four handoff files (as updated after critique 2), decisions.md, SYSTEM.md,
critique-1.md, critique-2.md, and build v3 (commit 7ae821c) on the test home, driven with
puppeteer. No source code was read. Screenshots:
`/tmp/claude-1000/s/404581130177/scratchpad/design/shots/02-camview-critic3/`; the ones cited are
copied to `evidence/critic3-*.jpg`.

This round ran the passes of critiques 1 and 2 again:
- phone 390 and 320, desktop, light and dark;
- owner outside, and a viewer on the home Wi-Fi;
- settings;
- a browser in another time zone, reduced motion and 200% text;
- the live watchdog.

It also reached states that critique 2 listed as not checked:
- "<name> didn't start live video" (the page dropped the incoming live video);
- a past video whose pieces never arrive (the page dropped them);
- Desk going offline and coming back while nothing was playing;
- the date picker;
- midnight passing while on today (the page's clock moved to 40 s before home midnight).

## Verdict

**No relevant issues. Critique 2's six fixes hold, and every state checked works as the spec
says.** Two Nits remain, and one of them belongs to the home rather than this view. Unless the owner
wants the Nits, the camera view leaves the loop here.

Critique 2's fixes, re-checked:
- C2-11 (crash): there were no page errors or panics in any pass, including the desktop settings
  pass that crashed in critique 2. The 20-run loop after the fixes was also clean.
- C2-12: a video picked during a connection loss plays when the connection is back (checked after
  the fix).
- C2-13: the older open videos (11:45:12, 11:47, 12:10) read "Cut short", and only the newest reads
  "Recording now". The drawer says "…when Desk stopped recording, so it can't be saved."
- C2-14, C2-15: at 200% text on a phone the page is 390 px wide; the owner controls, the toggle
  and the day bar wrap as intended, and the hour labels clear the bars.
- C2-16: the banner reads "Check your internet. This page updates by itself."

New states that work as the spec says:
- **Live didn't start (20 s):**
  - "Connecting to Desk…" until 20 s;
  - then "Desk didn't start live video" / "Its connection may be weak. Try again in a moment." /
    Try again, with the now bar "Live didn't start", announced assertively;
  - Try again brought live back.
- **A piece didn't arrive (30 s):**
  - "Loading the video…" until 30 s;
  - then "Part of this video didn't arrive" / "The connection may be slow." / Try again
    (`evidence/critic3-past-didnt-arrive.jpg`);
  - the row stays selected, and Try again played it.
- **Back online while idle:** Desk went offline, giving "Desk is offline" / "Seen just now. Its
  videos below still play." with the toggle disabled. When it came back, the stage read "Desk is
  back online" / "Watch live to see it now." with the toggle enabled, and live didn't start by
  itself (`evidence/critic3-idle-back-online.jpg`).
- **Date picker:**
  - the label opens it (`showPicker`), with `max` set to today in home time;
  - picking the 13th goes to "Yesterday" (`&day=2026-12-13`, 128 videos);
  - clearing the value does nothing.
- **Midnight:** at 00:00 home time the label turned "Yesterday", "›" enabled and "Today" appeared,
  while live kept going. The list went on updating (68 → 69 videos), and "Today" went to the new,
  empty day.

## Issues

### C2-17 · Nit (the home, not this view) · An abandoned open video reads "Recording now" until the camera's next video
- **Seen:** the 12:10 video had started just before Desk's camera was stopped, so it was never
  closed. After Desk came back, it was again the newest video, so it read "Recording now", the now
  bar said "still recording", and the drawer said "You can save it when it's done recording." That
  lasted about a minute, until the 12:11 video started; then it read "Cut short" (correct, and it
  stayed open 20 minutes later).
- **Breaks:** say what is true (SYSTEM §11), for that minute. The view can't know better from the
  list alone.
- **Change (home side):** when a camera connects again, the home closes that camera's open video as
  cut short. The view needs no change.

### C2-18 · Nit · At 200% text the sticky part takes 43% of a phone screen
- **Seen:** `evidence/critic3-zoom200-scrolled.jpg`. Scrolled down at 200% text on a 390 × 844
  phone, the stage (201 px) and the now bar (157 px, with its toggle on its own line) stay stuck:
  366 px. That leaves room for about two and a half rows.
- **Breaks:** nothing in the spec, and the list stays usable. It is a comfort issue for people who
  use large text, who are also the ones most likely to find a crowded list hard.
- **Change:** when text is large (a media query in `em`, which follows the browser's text size, for
  example `(max-height: 40em)`), only the stage sticks, or the stage uses the landscape rule's
  smaller size.

## Not checked

A real network loss (only simulated, by closing or filtering the page's socket), the home offline
from outside, a camera removed elsewhere, Share (headless Chrome has no share sheet), a 60-character
name (it needs a saved change), past-video load errors other than "didn't arrive", the video across
midnight (the clock was moved in the page only, so no such video existed), and Safari on iPhone.

## What works well

- Three rounds in, the view holds together: the same zones, the same words and the same announcements
  in every pass, light and dark, phone and desktop, owner and viewer.
- Every failure state found so far has one plain message, a way out ("Try again" or "Watch live")
  where one exists, and a reason next to any disabled button.
- The date picker and midnight behave like a calendar should: the day you look at stays put, and
  "Today" is always one tap away.

Setting check: nothing was saved, deleted or removed. In the settings passes, edits were made and
then cancelled, every Save tried was one that fails its checks, and the Remove confirm was closed
with Escape. One video was saved to the downloads folder of the test browser. Desk's camera was
stopped once (about 12:33 home time, about 20 s offline), which left the 12:33:01 video cut short.
The 12:10 cut-short video came from stopping the camera at the end of the critique 2 fix round. The
camera was stopped again at the end, as it was before this round.

RELEVANT ISSUES: no
