# Camera view

> **Redesigned 2026-12-27.** Where this file and [10-redesign.md](10-redesign.md) differ, 10-redesign.md is the page.

`/watch#camera=<id>[&day=YYYY-MM-DD][&settings]`: one camera, live or its videos of a day, and
(owner) its settings. Opened from a camera card on the [home overview](01-home.md). Follows
[SYSTEM.md](SYSTEM.md); the player, hour bar, rows with a drawer, inline confirm and sub-screen
patterns (SYSTEM §12-§16) were set here.

## Principles

- One stage for everything that plays, and one now bar under it that says what the stage shows.
  There is no catch-all status line: each message lives where its cause is (stage, row, banner,
  settings).
- A frozen or stopped picture never passes for live: it is dimmed and loses its "● Live" badge.
- Live starts by itself on open only when it can work and costs nothing unexpected; it stops when
  the page is hidden and resumes when it comes back.
- The day reads at a glance: an hour bar for the shape of the day, then the videos newest first,
  grouped by hour. Actions on a video live in the playing row's drawer, not on every row.
- Updates merge in place by period id: selection, drawer, confirm, jobs and scroll position are
  kept. The list never jumps under the person.
- A disabled control always has its reason on screen.
- Owner-only actions (Settings, Delete) are hidden for viewers.

## Layout

Top to bottom (phone):

| Zone | Who |
|---|---|
| Shared frame: top bar, banner slot, owner log-in panel | everyone |
| Header: quiet "‹ Cameras", "⚙ Settings" (owner; with a "Not saved" badge while edits wait); h1 the name (wraps, never cut) with its status beside it | everyone |
| Home notice (danger): "The home is offline." / "Videos kept on the server still play. Live video and changes wait until it's back." | owner outside, home offline |
| Stage (SYSTEM §12) | everyone |
| Now bar: what the stage shows + the live toggle at a fixed place on the right | everyone |
| Day bar: "‹" · "Today ▾" (date picker) · "›" (disabled on today) · quiet "Today" (only off today) | everyone |
| Hour bar (SYSTEM §13): caption "31 videos" (right: "Times are home time." when the browser's offset differs) | everyone |
| List: Day recap row (finished days), then hour groups ("22:00", "4 videos") of video rows | everyone |

- **Phone, upright** (under 60rem wide): the stage + now bar are one sticky block; the stage is
  capped at 28% of the screen height (`width: min(100%, calc(28vh * 16 / 9))`, centred). Hour
  headings stick under the block.
- **Phone on its side** (under 30rem tall): nothing sticky but hour headings; the stage and the now
  bar fit under the top bar.
- **Desktop** (60rem and up): the header on one row; two columns: stage + now bar on the left
  (sticky), the day bar + hour bar as a sticky list head on the right with the list under it.
- `--stick-top` (for hour headings and jump targets) follows the sticky part's height through a
  `ResizeObserver`.
- More than 20 videos in an hour: the 20 newest, then "Show 14 more from 15:00".

**Row** (SYSTEM §14): picture with the movement boxes drawn on it (2 px white, thin dark outline),
time ("22:41"; seconds only when two share a minute), "9 s of movement" / "Cut short" / ok badge
"Recording now", over it what was recognised, if anything was ("Pet", "Person and Pet"; [ARCHITECTURE](../ARCHITECTURE.md), Recognising what moved), optional neutral badge "Close to the camera". Selected: " · Playing", and the
drawer:

| Row | Drawer |
|---|---|
| Finished | "Save video" · "Share" (only where the browser can share the file) · "Delete" (owner) |
| Still recording | "You can save it when it's done recording." · "Delete" |
| Cut short | "This video was cut short when <name> stopped recording, so it can't be saved." · "Delete" |
| Day recap | "Save video" (if it exists) · "Save picture" · "Share" · quiet "Open picture" |

A video is **cut short** when it is still open but the camera is offline or has a newer video (it
records one at a time). The Day recap row has a 1 px border: "Day recap" / "10 s video of the
day" (or "Picture of the day" when the video is gone).

## Stage and now bar

| State | Stage message (title / line / button) | Now bar | Toggle |
|---|---|---|---|
| Connecting (message after 1 s) | **Connecting to <name>…** | "Connecting…" | "Stop live" |
| Live | none; badge "● Live" + full screen | "● Live now" | "Stop live" |
| Didn't start (20 s) | **<name> didn't start live video** / Its connection may be weak. Try again in a moment. / [Try again] | "Live didn't start" | "Watch live" |
| No frame for 8 s | **Live stopped** / No video from <name> for 8 seconds. / [Try again] | "Live stopped" | "Watch live" |
| Stopped by the person | **Pick a video below, or watch live.** | "Not playing" | "Watch live" |
| Idle, browser saves data | same + "Live doesn't start by itself while your browser saves data." | "Not playing" | "Watch live" |
| Camera offline | **<name> is offline** / Seen 1 h ago. Its videos below still play. | "<name> is offline" | disabled |
| Retired and offline | **<name> is retired** / Its videos below still play. | "<name> is offline" | disabled |
| Back online | **<name> is back online** / Watch live to see it now. | "Not playing" | "Watch live" |
| Not connected | **Not connected** / Live starts again when the connection is back. (or "You can watch when the connection is back.") | "Not connected" | disabled |
| Home offline (outside) | **The home is offline** / Live video waits until it's back. Videos kept on the server still play. | "The home is offline" | disabled |
| Past video loading (message after 1 s) | **Loading the video…** on its picture | "Today, 15:02" | "Watch live" |
| Playing | none; badge "Today 15:02"; the controls (below), from 0:00 | "Today, 15:02 · 24 s video" ("· still recording") | "Watch live" |
| Waits for video | a turning ring around play (no dimming) | unchanged | |
| Ended | [‹ Earlier video] [Later video ›] (same day only) | unchanged | |
| Day recap | none; badge "Day recap"; plays once, muted | "Sat 12 Dec · Day recap" / "· Picture of the day" | "Watch live" |
| Deleted here / elsewhere | **Video deleted.** / **This video was deleted.** + Pick another video, or watch live. | "Not playing" | "Watch live" |

While a past video shows and live can't start, a second now-bar line says why and describes the
disabled toggle. Day words: "Today", "Yesterday", "Sat 12 Dec" (year when not this year); now bar
"<day>, 15:02", badge "<day> 15:02".

Past video errors (the row stays selected): **This video is gone** / It may have been deleted to
make room. · **This video is at home** / The home is offline. It plays again when the home is back.
· **This video is on <name>** / <name> is offline. It plays again when it's back. · **Part of this
video didn't arrive** / The connection may be slow. / [Try again] · **Not connected** / The video
plays again when the connection is back. · **This browser can't play these videos** / Use the
latest Safari, Chrome, Edge or Firefox. · **This browser can't play this video** / Try another
browser, or Save video and open it in a video player. · **Couldn't play this video** / <reason>. /
[Try again].

**Controls over a recording** (`playbar.rs`; the recap's player has them too): in the middle "back
10 seconds", play or pause, "forward 10 seconds"; below, "1:03 / 5:00", full screen, and a line to
tap or drag anywhere, lighter where the video is here already. Its length is known from the start,
and a part that isn't here is fetched first when it's asked for; up to 60 s ahead are fetched, less
where the browser holds less. They hide 3 s after the last touch while it plays, never while it
stands still. A finger on the picture shows and hides them, twice at a side jumps 10 s; a mouse
plays and pauses. Keys: Space or K, ← → 5 s, J L 10 s, Home, End, F.

## Behaviour

**Open.** Push `#camera=<id>`; show at once the name and status from the overview's list, the
latest picture, skeletons for the hour bar and list; focus the h1; title "<name> · Old Phone Home Cam". Load
the day's periods and (finished days) its summary. Auto-start live only when the camera is online,
the page is connected and visible, the home is not offline, and the browser doesn't ask to save
data. From the address (reload, link): the same, after connecting; an unknown id shows the
overview with "That camera isn't in this home any more."; a bad or future day means today.

**Live.** "Watch live": close any confirm, deselect the row, stop the past video; the toggle turns
to "Stop live" at once, so connecting can be cancelled. First frame: badge, "● Live now", "Live
video from <name>." said. "Stop live": stop at once, last frame dimmed, "Live stopped." said. The
page hidden: stop; visible again: resume if it was live and still can. A connection that comes back
resumes live, unless the person picked something else meanwhile. Full screen (live only) on the
stage element; on iPhone the video's own full screen.

**Talk.** Under the live video, for the owner, when the camera can play sound and the page isn't in
the Android app: "Hold to talk" (52 px high, a microphone). Down: "Opening the microphone…", then red,
"Let go to send · 0:02" and "Speak now." Up: "Sending…", "Playing…" with "Kitchen is playing it.", then
"✓ Played on Kitchen." (4 s). Shorter than half a second is a tap: it goes on, "Tap to send · 0:02" with
"Cancel". Space, Enter and a screen reader's click do the same. At 30 s it is sent by itself; leaving
the page forgets it. Failures under the button: "⚠ It wasn't played: the camera is offline." The
camera's settings have "Your voice": Quiet, Normal or Loud, and "Play a test sound" (three notes).

**Recognise what moves** (a check in the camera's settings, off at first; shown only when its home computer
can). Its hint says what it does, where, and that it misses some.

**Past video.** Tapping a row stops live, selects the row (it grows downward, no scroll) and plays
from 0:00 (the first piece starts at 0, so the controls match the saved file). Newest request
wins. "Playing the 15:02 video." said. End buttons step to the next row down / up, across hours,
scrolled into view if needed.

**Jobs** run per row, one at a time, and keep running across selection, day changes and live;
their message stays on their own row.

- Save video: "Saving…"; "Getting the video ready: 40%"; then "✓ Saved to your downloads." (4 s).
  File `<camera>-<YYYY-MM-DD-HH-MM>.mp4`; summary `<camera>-<YYYY-MM-DD>-recap.mp4|jpg`.
  The video says in its own details when it was filmed, by which camera and in which home (see
  ARCHITECTURE.md, Saved videos).
- Share: "Preparing…" with progress; then "Share now" (primary, focused) and "Ready. Tap Share
  now."; the system share sheet; a cancel says nothing. The file is kept 60 s.
- Delete (owner, SYSTEM §15): "Delete this video everywhere? It can't be undone."; focus on Cancel.
  It also closes when another row, live or a day is picked. Done: the row goes (counts and hour
  bar update), the stage says "Video deleted.", focus to the next older row, else newer, else the
  empty panel's title. Failure: "⚠ Couldn't delete: <reason>. Try again." and the confirm stays.

**Days.** "‹" / "›" / the date picker (max today, home time) / "Today". The address gets
`&day=YYYY-MM-DD` (none for today) by replace, not push. The list becomes a skeleton at once (never
the old day's rows, never the empty text before the answer); the stage is not touched; answers for
a day no longer shown are dropped; the day bar is scrolled into view.

**Hour bar.** Tap or drag jumps to the hour (or the nearest one with videos) under the sticky
parts, smooth unless reduced motion. One tab stop with arrow keys, Home / End; Enter jumps and
focuses that hour's first row. The hour whose heading is at the top is underlined.

**Keep up to date.** The camera from the overview's list (20 s). Today's list every 20 s while
visible, and at once on reconnect or when the page shows again; past days once. Merges keep
everything in place and keep the first visible row where it was. Two failed re-reads: caption
"Couldn't update. Showing 14:02.". A camera removed elsewhere: stop live; notice "<name> was
removed from this home." / "Its videos can't be opened from here any more." + "‹ Cameras". Past
midnight on today: the same date stays, now "Yesterday", refreshed 5 more minutes.

**Back.** "‹ Cameras", gesture or browser back: the overview at the same scroll, focus on the
card, live stopped. Opened from the address: "‹ Cameras" replaces the address with `/watch`
instead of leaving the site.

## List states

| State | Hour bar caption | List |
|---|---|---|
| Loading (text after 1 s) | "Loading…" | 5 skeleton rows |
| Today, nothing, online | "No videos" | **No videos yet today** / <name> records a video when something moves. Watch live to see it now. |
| Today, nothing, offline | "No videos" | **No videos yet today** / <name> is offline, so it isn't recording. |
| Past day, nothing | "No videos" | **No videos on <day>** / Nothing moved in front of <name> that day, or its videos were deleted to make room. |
| Past day, only the summary | "No videos" | summary row + **The videos from <day> are gone** / They were deleted to make room or by the owner. The day recap above is kept. |
| Failed | "Couldn't load" | **Couldn't load the videos for <day>** / ⚠ <reason>. / [Try again] |
| Not connected, nothing loaded | — | **Not connected** / The videos show when the connection is back. |

The summary shows only on finished days that have one; if it fails, it is left out (the list is the
record). Not connected: drawer buttons disabled with "You can do this when the connection is back."
Home offline (outside): Save, Share and Delete stay enabled (the server has what it has).

## Settings (owner)

`#camera=<id>&settings`, a sub-screen (SYSTEM §16): "‹ <name>", h1 "<name> settings" (+ "Not
saved"), one panel. Opening stops live (it resumes on return); the camera view stays mounted.
Unsaved edits are kept per camera while the page lives.

- **Name**.
- **Video**: Quality "Low (480p)" / "Medium (720p)" / "High (1080p)" (+ "<n>p (current)" when the
  stored height is another); "Frames per second" (1 to 30. Fewer frames use less space.); "Picture"
  "Turns with the camera" (default) / "Fixed: standing up" / "Fixed: on its left side" / "Fixed: on
  its right side" / "Fixed: upside down" (Fix it if the video comes out turned, as for a phone lying
  flat. Seen from behind the camera. A browser camera turns with its screen.); "Keep
  before movement" / "Keep after movement" [ ] seconds (Up to 30 seconds each.).
- **Between videos**: "A picture every [ ] seconds" / "Nothing" (+ "Low-quality video", checked,
  only when the camera already uses it: "Set up outside this page. Pick another choice to replace
  it.").
- **Where to keep its video**: "Same as the home" (Now: at home and on the server.) / "Choose for
  this camera" → "On this camera", "At home", "On the server" (only with a server).
- **Retired**: "It stays here with its videos and isn't counted as offline. For a camera you've put
  away."
- Save / Cancel as in Video kept (01-home). Checks: "⚠ Give the camera a name."; "⚠ Use 60
  characters or fewer."; "⚠ Use a whole number from 1 to 30."; "⚠ Use a whole number from 0 to
  30."; "⚠ Use a whole number of seconds, from 1 to 3600."; "⚠ Pick at least one place.". What the
  form doesn't show is sent as stored. Done: "✓ Saved." (offline camera: "✓ Saved. <name> gets them
  when it's back online.", 6 s); a new name shows at once everywhere.
- **Remove this camera** (h2): "It stops recording here, and its videos can't be opened from here
  any more. To keep them in view, mark it Retired instead." [Remove camera] → "Remove <name>? Its
  videos can't be opened from here after this. To come back, it has to be approved again." Done:
  back to the overview with "<name> was removed." / "To bring it back, approve it again when it
  asks to join."
- Not connected / home offline: Save and Remove disabled with "Not connected. You can save when
  the connection is back." / "The home is offline. You can save when it's back."

## Roles and connection

- Viewer: no Settings, no Delete. Owner logs in on the home Wi-Fi: they appear in place. Owner
  login ends: they go; an open confirm closes; settings go back to the view (edits kept).
- Log out outside: the login page, address `/watch`.
- Connection lost: the shared banner; header status "○ Not known right now"; live toggle and row
  actions disabled with their reason. The view never shows red text for a connection problem.

## Words

- Lengths: "7 s", "2 min 10 s", "1 h 12 min"; rows "… of movement"; the video "24 s video".
- Counts: "1 video", "31 videos". Order: newest first; the summary before the hours.
- All times in home time, 24 h.
- Error reasons, as on the overview, plus: "this video is gone"; "it's kept at home, and the home is
  offline"; "it's kept on <name>, which is offline"; "part of it didn't arrive"; "the video is too
  big for this browser" / "the file couldn't be made".

## Accessibility

- Tab order: frame, "‹ Cameras", "Settings", on-picture buttons, video controls, live toggle,
  day bar, hour bar (one stop), rows (the selected row's drawer after it), "Show more".
- Focus: the h1 on open; "Settings" on return from settings; the opened card on return to the
  overview.
- Rows are buttons; the playing one has `aria-current="true"`. Drawer buttons name their video:
  "Save the 15:02 video", "Delete the 15:02 video". The live toggle has no `aria-pressed`.
- Stage messages go through the frame's polite / assertive regions, once each; problems are
  assertive.
- Escape closes the innermost: Delete confirm, Remove confirm, owner log-in panel.
- Every target is at least `--tap`, except the hour bar's columns, whose job the list does at full
  size.
- Reduced motion: no smooth scroll, no pulse. Only live autoplays, when asked for or auto-started.
