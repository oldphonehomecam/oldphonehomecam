# Camera view: information architecture and words

The data model is unchanged: a camera (name, online, retired, settings), its periods (start, end,
open, kind, picture, movement boxes), one summary per finished day (picture, 10 s video), all in
the home's time zone. This file fixes how each thing is named and where it is disclosed. Fixed
app-wide words: SYSTEM §11.

## 1. Objects and how they relate

```
Camera view (#camera=<id>[&day=…])
├─ Camera            → header: name (h1), status; Settings (owner)
│   └─ Settings      → settings screen (#camera=<id>&settings): name, video, between videos,
│                       where to keep its video, retired; Remove this camera
├─ Stage             → one at a time: live, a past video, the day summary
│   └─ Now bar       → what the stage shows + Watch live / Stop live
└─ Day (home time)   → day bar
    ├─ Hour bar      → videos per hour, jump
    ├─ Day summary   → row (finished days only) → plays on the stage; Save / Share / Open picture
    └─ Hours         → hour groups → video rows (period) → plays on the stage;
                        drawer: Save video / Share / Delete (owner)
```

A "period" is called a **video** everywhere in the UI. Light-change periods (no video) are not
listed (as today).

## 2. Labels: old → new

| Today | New | Where |
|---|---|---|
| "‹ Cameras" (bordered) | "‹ Cameras" (quiet) | header |
| "Desk" (h2) | "Desk" (h1) + status "● Online" / "● Offline · seen 1 h ago" / "● Retired" / "○ Not known right now" | header |
| "Live" / "Offline" (button) | "Watch live" / "Stop live"; offline is said by the status and the stage | now bar |
| (no stop) | "Stop live" | now bar |
| "live" (status) | "● Live now"; badge "● Live" | now bar, stage |
| "waiting for the camera…" | "Connecting…" / "Connecting to Desk…" | now bar / stage |
| "live stopped: no video from the camera for 8 s" | "Live stopped" / "No video from Desk for 8 seconds." | stage |
| "live stopped: the connection was lost" | "Live stopped" / "The connection was lost. Live starts again when it's back." | stage |
| "the camera did not start live video" | "Desk didn't start live video" / "Its connection may be weak. Try again in a moment." | stage |
| "loading 22:59:05…" | "Loading the video…" (after 1 s) | stage |
| "Sun 13 Dec 2026 · 22:59:05" | "Today, 22:59 · 24 s video"; badge "Today 22:59" | now bar, stage |
| "‹ day" / "day ›" | "‹" / "›" (names "Previous day" / "Next day") | day bar |
| "Sun 13 Dec 2026" | "Today ▾" / "Yesterday ▾" / "Sat 12 Dec ▾" / "Fri 12 Dec 2025 ▾" | day bar |
| (none) | "Today" (jump back) | day bar |
| (none) | "31 videos" / "1 video" / "No videos"; "Times are home time." | hour bar caption |
| (recap block) | "Day summary" / "10 s video of the day" / "Picture of the day" | summary row |
| "Save picture" / "Save video" / "Share" (recap) | same words, in the summary row's drawer; + "Open picture" | drawer |
| alt "the day in pictures" | alt "" (the row's text names it) | summary row |
| "22:59:05 · 8 s" | "22:59" / "8 s of movement" (seconds only when two share a minute) | row |
| "· recording now" | badge "Recording now" | row |
| "· cut short" | "Cut short" | row |
| "· close to the camera" | badge "Close to the camera" | row |
| "Save" (MP4) | "Save video" | drawer |
| (none for videos) | "Share" → "Preparing…" → "Share now" | drawer |
| "preparing the file…" | "Getting the video ready: 40%" | row message |
| "saved desk-2026-12-13-23-00.mp4" | "✓ Saved to your downloads." | row message |
| "Delete" / "Click again to delete" | "Delete" → "Delete this video everywhere? It can't be undone." + "Delete" / "Cancel"; "Deleting…" | drawer |
| (nothing after delete) | stage "Video deleted." | stage |
| "Nothing recorded this day." | empty panels (Playbook §2) | list |
| "Camera settings" (fold) | "Settings" (header button) → "Desk settings" (h1) | header / settings screen |
| "Name" | "Name" | settings |
| "Height" 480p / 720p / 1080p | "Quality": "Low (480p)" / "Medium (720p)" / "High (1080p)" | settings |
| "fps" | "Frames per second" + hint "1 to 30. Fewer frames use less space." | settings |
| "Before (s)" / "After (s)" | "Keep before movement [ ] seconds" / "Keep after movement [ ] seconds" + hint "Up to 30 seconds each." | settings |
| "Still every (s, 0 = none)" | "Between videos": "A picture every [ ] seconds" / "Nothing" (/ "Low-quality video") | settings |
| "Video kept" + "as the home says" | "Where to keep its video": "Same as the home" (hint "Now: at home and on the server.") / "Choose for this camera" | settings |
| "on the camera" / "at home (the agent)" / "on the server" | "On this camera" / "At home" / "On the server" | settings |
| "Retired: keep its recordings, stop counting it as offline" | "Retired" + hint "It stays here with its videos and isn't counted as offline. For a camera you've put away." | settings |
| "Save" / "saved" | "Save" / "Saving…" / "✓ Saved." | settings |
| "Removing keeps its recordings; the camera must be approved again to come back." | h2 "Remove this camera" + "It stops recording here, and its videos can't be opened from here any more. To keep them in view, mark it Retired instead." | settings |
| "Remove camera" / "Click again to remove this camera" | "Remove camera" → "Remove Desk? Its videos can't be opened from here after this. To come back, it has to be approved again." + "Remove" / "Cancel"; "Removing…" | settings |
| (nothing after removal) | overview notice "Desk was removed." / "To bring it back, approve it again when it asks to join." | overview |

**Fallback strings** (to check while building; decisions.md "To check"):
- Settled while building (critique 1, C2-09): a removed camera's videos can't be opened in the
  viewer any more, so the Remove texts above use this wording:
  "It stops recording here, and its videos can't be opened from here any more. To keep them in view,
  mark it Retired instead." (section text) and "Remove Desk? Its videos can't be opened from here
  after this. To come back, it has to be approved again." (confirm).
- If a camera that was offline does not get saved settings when it reconnects, the offline save note
  becomes "✓ Saved. <name> is offline; open this again when it's back to send them." (Today's
  behaviour sends them at once when connected; the assumption is that it also sends them on
  reconnect.)

## 3. Progressive disclosure

| Level | Always visible | One tap | Two taps |
|---|---|---|---|
| L1 | stage (live by default), now bar, name and status, the day's rows with pictures and times | play a past video; Watch live / Stop live | — |
| L2 | day bar, hour bar, hour headings | another day; jump to an hour; Save video / Share (in the playing row) | Share now; date picker day |
| L3 | movement boxes, "Close to the camera", lengths | Day summary (finished days) | Open picture |
| L4 | "Settings" (owner, quiet) | Delete (in the playing row); settings screen | Delete confirm; Remove confirm |

## 4. Roles

| Part | Home Wi-Fi viewer | Owner (home Wi-Fi or outside) |
|---|---|---|
| Header "Settings" | hidden | shown |
| Live, days, hour bar, rows, play | yes | yes |
| Save video, Share, summary Save / Share / Open picture | yes | yes |
| Delete | hidden | in the playing row's drawer |
| Settings screen, Remove camera | not reachable (the address `&settings` opens the camera view instead) | yes |
| "Owner log in" | top bar; the panel opens above the camera view | — |

Outside, only the owner gets this far (login first). Owner-only controls are hidden, not disabled:
the home refuses them anyway.

## 5. Error reasons

Used in "Couldn't <action>: <reason>. …". Same mapping as the overview (01-home IA §5), plus:

| Reply / cause | Reason words |
|---|---|
| home offline (outside) | "the home is offline" |
| not connected / "disconnected" | "the connection was lost" |
| owner login needed / refused | "your owner login has ended; log in again" |
| "this period has no video" | "this video is gone" |
| "this video is kept at home (or on the camera), and the home's agent is offline" | "it's kept at home, and the home is offline" |
| "this video is kept on the camera, which is offline" | "it's kept on <name>, which is offline" |
| "the piece did not arrive" | "part of it didn't arrive" |
| "cannot make the file" / out of memory | "the video is too big for this browser" (memory) / "the file couldn't be made" |
| "tick at least one place to keep this camera's video" | shown as the group error "⚠ Pick at least one place." |
| anything else | the reply text as sent, first letter lower-case |

## 6. Naming and ordering rules

- Times: "15:02" (24 h, home time); seconds only to tell apart two videos in the same minute.
  Day words: "Today", "Yesterday", then "Sat 12 Dec", with the year when not this year. Now bar:
  "<day>, 15:02"; badge "<day> 15:02".
- Lengths: under a minute "7 s", then "2 min 10 s", then "1 h 12 min"; on rows always "… of
  movement"; for the video itself "24 s video".
- Counts: numerals, singular for one: "1 video", "31 videos", "4 videos" (hour heading).
- Order: newest first: hours newest first, rows newest first in an hour; the summary row before
  the hours.
- Hour headings: "15:00" (the hour's start), count on the right.
- File names: as today (`<camera>-<YYYY-MM-DD-HH-MM>.mp4`, `<camera>-<YYYY-MM-DD>-recap.jpg|mp4`).
- Address: `#camera=<id>`, `&day=YYYY-MM-DD` (not for today), `&settings`.
