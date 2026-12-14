# Camera view: states and edge cases

Every state of the screen, what shows, and what the person can do. Tokens and patterns:
[SYSTEM.md](../SYSTEM.md). Copy is exact; `<…>` is filled in (`<name>` = the camera's name,
`<day>` = "Today" / "Yesterday" / "Sat 12 Dec"). Times follow SYSTEM §11.

## 1. Stage

Message = the centred box on the picture (Blueprint §4): **title** / line / [buttons]. "Dimmed" =
the picture under a 50% black layer. Unless stated, no badge shows with a message.

### Live and idle

| State | Picture | Message | Badge | Now bar | Toggle |
|---|---|---|---|---|---|
| Opening, auto-start on, first 1 s | latest picture, dimmed | none | none | "Connecting…" | "Stop live" |
| Connecting over 1 s | latest picture, dimmed | **Connecting to <name>…** | none | "Connecting…" | "Stop live" |
| Live | video | none | "● Live" + full screen | "● Live now" | "Stop live" |
| Live didn't start (20 s) | latest picture or last frame, dimmed | **<name> didn't start live video** / Its connection may be weak. Try again in a moment. / [Try again] | none | "Live didn't start" | "Watch live" |
| Live went quiet (8 s) | last frame, dimmed | **Live stopped** / No video from <name> for 8 seconds. / [Try again] | none | "Live stopped" | "Watch live" |
| Stopped by the person | last frame, dimmed | **Pick a video below, or watch live.** | none | "Not playing" | "Watch live" |
| Idle on open: browser saves data | latest picture, dimmed | **Pick a video below, or watch live.** / Live doesn't start by itself while your browser saves data. | none | "Not playing" | "Watch live" |
| Camera offline | latest picture, dimmed (black if none) | **<name> is offline** / Seen 1 h ago. Its videos below still play. (never seen: "Its videos below still play.") | none | "<name> is offline" | disabled |
| Camera retired and offline | same | **<name> is retired** / Its videos below still play. | none | "<name> is offline" | disabled |
| Camera came back online | latest picture, dimmed | **<name> is back online** / Watch live to see it now. | none | "Not playing" | "Watch live" |
| Not connected | last frame / picture, dimmed | **Not connected** / Live starts again when the connection is back. (if live was on) or "You can watch when the connection is back." | none | "Not connected" | disabled |
| Home offline (outside) | latest picture, dimmed | **The home is offline** / Live video waits until it's back. Videos kept on the server still play. | none | "The home is offline" | disabled |
| No latest picture anywhere | black | as the row says | | | |

### Past video and summary

| State | Picture | Message | Badge | Now bar |
|---|---|---|---|---|
| Loading, first 1 s | the period's picture (or black) | none | none | "<day>, 15:02" |
| Loading over 1 s | the period's picture, dimmed | **Loading the video…** | none | "<day>, 15:02" |
| Playing | video, native controls from 0:00 | none | "<day> 15:02" | "<day>, 15:02 · 24 s video" |
| Waiting for data mid-play (over 1 s) | video | **Loading…** (title only, no layer) | "<day> 15:02" | unchanged |
| Ended | last frame | end buttons only: [‹ Earlier video] [Later video ›] | "<day> 15:02" | unchanged |
| Still recording | video so far | none | "<day> 15:02" | "<day>, 15:02 · still recording" |
| Summary video | video, native controls | none | "Day summary" | "<day> · Day summary" |
| Summary picture only | the picture, no controls | none | none | "<day> · Picture of the day" |
| Deleted by the person | last frame, dimmed | **Video deleted.** / Pick another video, or watch live. | none | "Not playing" |
| Deleted elsewhere (gone on a re-read) | last frame, dimmed | **This video was deleted.** / Pick another video, or watch live. | none | "Not playing" |

### Past video errors (assertive; the row stays selected)

| Cause (today's text) | Title / line / button |
|---|---|
| no pieces ("this period has no video") | **This video is gone** / It may have been deleted to make room. |
| kept at home, home offline (outside) | **This video is at home** / The home is offline. It plays again when the home is back. |
| kept on the camera, camera offline | **This video is on <name>** / <name> is offline. It plays again when it's back. |
| a piece didn't arrive in 30 s | **Part of this video didn't arrive** / The connection may be slow. / [Try again] |
| connection lost while loading | **Not connected** / The video plays again when the connection is back. (and it retries by itself then) |
| browser has no Media Source / `ManagedMediaSource` | **This browser can't play these videos** / Use the latest Safari, Chrome, Edge or Firefox. |
| codec not playable / unknown codec | **This browser can't play this video** / Try another browser, or Save video and open it in a video player. |
| anything else | **Couldn't play this video** / <reason>. / [Try again] |

## 2. List and hour bar

| State | Hour bar | List |
|---|---|---|
| Loading, first 1 s | skeleton: 24 bars at 30% height in `--surface-2`, pulsing; caption empty | 5 skeleton rows (picture block + two bars, 60% and 35% wide), no headings |
| Loading over 1 s | same; caption "Loading…" | same |
| Day with videos | bars; caption "31 videos" | summary row (finished days with one), then hour groups |
| Today, nothing yet, camera online | baseline ticks up to now; caption "No videos" | empty panel: **No videos yet today** / <name> records a video when something moves. Watch live to see it now. |
| Today, nothing yet, camera offline | same | **No videos yet today** / <name> is offline, so it isn't recording. |
| Past day, no videos, no summary | baseline ticks; "No videos" | **No videos on <day>** / Nothing moved in front of <name> that day, or its videos were deleted to make room. |
| Past day, no videos, summary exists | same | summary row, then panel: **The videos from <day> are gone** / They were deleted to make room or by the owner. The day summary above is kept. |
| List query failed | caption "Couldn't load" | panel: **Couldn't load the videos for <day>** / ⚠ <reason>. / [Try again] (secondary) |
| Not connected, nothing loaded for this day | caption empty | panel: **Not connected** / The videos show when the connection is back. |
| Re-read failed twice (list kept) | caption right: "Couldn't update. Showing 14:02." | unchanged |
| An hour with more than 20 | its bar as usual | 20 newest + "Show <n> more from 15:00" |
| A very busy day (hundreds) | bars scale to the busiest hour | cap per hour keeps the page short; pictures load only near the screen |

Empty panels follow SYSTEM §10 (title `--fs-lg` 600, `tabindex="-1"` on the title so focus can land
there after the last delete). The day is never shown with the previous day's rows, and the empty
text never shows before the day's answer.

## 3. Day summary

| State | Shows |
|---|---|
| Today | nothing (no summary is made until the day ends) |
| Finished day, summary not made yet (just after midnight, or the home was off) | nothing |
| Picture and video | summary row "Day summary" / "10 s video of the day" |
| Picture only (video older than 90 days) | "Day summary" / "Picture of the day" |
| Summary query or fetch failed | nothing (it is an extra; the list is the record). Logged to the console. |
| Summary arrives after the list | inserted above the first group; the list doesn't move under the person (anchoring, Interaction §8) |
| Its count disagrees with the list (F-014) | the row prints no count; the picture's own text stays as made |

## 4. Rows

| State | Shows |
|---|---|
| Picture loading | skeleton block |
| Picture loaded | picture + movement boxes |
| No picture (none stored, or failed) | "No picture" on `--surface-2` |
| Finished | "15:02" / "7 s of movement" |
| Still recording (open, camera online, and the camera's newest video) | "15:02" / ok badge "Recording now"; drawer explains Save |
| Cut short (open, and the camera is offline or has a newer video: it records one at a time; critique 2, C2-13) | "15:02" / "Cut short"; drawer explains Save |
| Big movement | + neutral badge "Close to the camera" |
| Two rows in the same minute | both show seconds: "15:02:10", "15:02:48" |
| Selected (on the stage) | `--surface`, accent edge, "15:02 · Playing", drawer open |
| Saving / preparing to share | busy button; "Getting the video ready: 40%" |
| Saved | "✓ Saved to your downloads." (4 s) |
| Ready to share | "Share now" (primary), "Ready. Tap Share now." |
| Job failed | "⚠ Couldn't save: <reason>. Try again." / "⚠ Couldn't share: …" |
| Delete confirm | sentence + "Delete" (danger) + "Cancel" |
| Deleting | both disabled, "Deleting…" |
| Delete failed | confirm stays, "⚠ Couldn't delete: <reason>. Try again." |
| Not connected | drawer buttons disabled; drawer line "You can do this when the connection is back." |
| Home offline (outside) | "Save video" / "Share" stay enabled (videos on the server work; a home-only video fails with its reason); "Delete" stays enabled (the server passes it on) |

## 5. Connection, home, roles

| State | Banner | Header status | Live toggle | Day bar | Row actions | Settings |
|---|---|---|---|---|---|---|
| Connected | none | from the list | by camera state | enabled | enabled | enabled |
| Connection lost | shared warn/danger banner (01-home Playbook §1) | "○ Not known right now" | disabled (stage says why) | enabled (a new day shows the "Not connected" panel) | disabled with the line | Save and Remove disabled: "Not connected. You can save when the connection is back." |
| Back after a loss | "Connected again." 3 s | refreshed | live resumes if it was on | | enabled | enabled |
| Home offline (outside) | none (the overview shows it in its status card) | camera status from the server ("Offline") | disabled | enabled | Save/Share/Delete enabled | Save and Remove disabled: "The home is offline. You can save when it's back." |
| Viewer (home Wi-Fi) | | | | | no Delete | no "Settings" button |
| Owner | | | | | Delete in drawer | "Settings" shown |
| Owner login ended (home Wi-Fi) | shared info banner "Your owner login has ended. Log in again to make changes." | | | | Delete disappears; an open confirm closes | "Settings" disappears; if open, back to the camera view (edits kept in memory) |
| Owner logs out outside | — | the login screen replaces the page | | | | |
| Camera removed elsewhere | | notice under the header: "<name> was removed from this home." / "Its videos can't be opened from here any more." + quiet "‹ Cameras" | disabled | disabled | disabled | hidden |

The camera view itself never shows a red line of text for a connection problem: the banner does.

## 6. Settings screen

| State | Shows |
|---|---|
| Fresh | saved values; no badge; no Cancel |
| Changed | "Not saved" badge (h1 and the camera view's Settings button); "Cancel" |
| Check failed | "⚠ …" under the field, 2 px `--danger` border, `aria-invalid`, focus on it; nothing sent |
| Saving | "Saving…"; fields disabled |
| Saved | "✓ Saved." 4 s (offline camera: "✓ Saved. <name> gets them when it's back online." 6 s) |
| Save failed | "⚠ Couldn't save: <reason>. Your changes are still here; try again." |
| Not connected / home offline | Save and Remove disabled with the line above the buttons |
| Camera uses low-quality video between videos | third choice "Low-quality video" checked, hint "Set up outside this page. Pick another choice to replace it." |
| Stored height not 480/720/1080 | Quality shows "<n>p (current)" selected |
| Remove confirm | "Remove <name>? Its videos can't be opened from here after this. To come back, it has to be approved again." + "Remove" + "Cancel" |
| Removing | "Removing…", both disabled |
| Remove failed | "⚠ Couldn't remove: <reason>. Try again." above the confirm buttons |
| Removed | overview with notice "<name> was removed." |

## 7. Stress and odd cases

| Case | Rule |
|---|---|
| Camera name 65 characters | h1 wraps (never cut); the header status drops under it; stage messages wrap inside their box; now bar texts don't contain the name except offline ones, which wrap to 2 lines then ellipsis; file names keep letters and digits (as today); `document.title` uses the full name |
| 62 videos a day (real maximum) | about 12-15 hour groups; the hour bar shows the shape of the day; no cap reached unless one hour has more than 20 |
| Over 1,000 a day (test camera) | cap of 20 per hour + "Show more"; lazy pictures; the hour bar scales to the busiest hour |
| One hour with 1 video, the busiest with 40 | the single one's bar is still 6 px tall (min height), so it is visible |
| Long movement | "2 min 10 s of movement", "1 h 12 min of movement" |
| Very long video saved on a phone (up to 10 min) | progress shows; if the browser runs out of memory: "⚠ Couldn't save: the video is too big for this browser. Try on a computer." |
| Video across midnight | it belongs to the day its movement started (as today); listed only there |
| Daylight-saving day (23 or 25 h) | the hour bar keeps 24 clock-hour columns: the repeated hour adds both hours' videos into one column; the skipped hour is a baseline tick |
| Browser in another time zone | all times in home time; caption right "Times are home time." |
| Camera filming upright (portrait) | the 16:9 stage keeps its size; the video sits in the middle with black sides (`contain`); row pictures are cropped (`cover`) with boxes scaled to the crop |
| 320 px wide | day bar: "‹" 44 + label 10rem + "›" 44 + gaps = 264 px; "Today" wraps under it when present; drawer buttons wrap, each full width |
| 200% text zoom | row heights grow (min-height, not height); now bar text wraps to 2 lines; the sticky block grows and `--stick-top` follows |
| Phone on its side | nothing sticky but hour headings; the stage fills the width |
| Slow outside link (a 96 s video took 35 s to load in QA) | playback starts at the first chunk; "Loading…" only if it stalls over 1 s; Save shows real progress |
| Double tap on a row | the second tap is a no-op (already selected); no restart |
| Double tap on "Delete" | the second tap lands on the confirm sentence or "Cancel" area, never on the danger button |
| Two quick day changes | answers for the old day are dropped |
| Tapping a row while a Save of another row runs | both continue; the save's line stays on its own row |

## 8. Browsers

| Browser | Note |
|---|---|
| Safari on iPhone (current) | live and past videos through `ManagedMediaSource` (as today); `playsinline` and `muted` so live can start without a tap; full screen through `webkitEnterFullscreen` (no badge there); date picker via the native input (`showPicker` where present); "Share" works and is how a video goes into Photos |
| Chrome on Android | full screen on the stage element; `saveData` honoured; share sheet for files |
| Desktop Chrome / Edge / Firefox | "Share" hidden where files can't be shared; downloads as today |
| Any browser without Media Source | stage message "This browser can't play these videos"; pictures, list, Save video still work |
