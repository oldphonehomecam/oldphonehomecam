# Camera view: interaction flow

What happens on each action, in order. Layout: [UX_Layout_Blueprint.md](UX_Layout_Blueprint.md).
States: [EdgeCase_State_Playbook.md](EdgeCase_State_Playbook.md). Words:
[Information_Architecture_Taxonomy.md](Information_Architecture_Taxonomy.md).

Behaviour changes against today are marked **[change]** with the friction item they fix. The data
model is unchanged (Period: start, end, open, kind, picture, boxes; recaps per day; camera
settings). Nothing here needs the home computer or the server to change.

## 1. Open the view

1. Tap / Enter on a camera card (overview): remember the overview's `scrollY` and the camera id;
   push `#camera=<id>` **[change: id in the address]**; show the camera view; scroll to top.
2. At once, without waiting for anything: header with the name and status from the overview's
   camera list; stage showing the camera's latest picture (from the shared picture cache; black if
   none); now bar idle; day = today in home time; day bar; hour bar and list as skeletons
   (Playbook §2).
3. Focus moves to the h1 (`preventScroll`); `document.title` = "<name> · homecam"
   **[change, F-013]**.
4. Start at the same time: the day's periods query, the day's summary query (finished days only:
   skip for today), and, if the auto-start rule holds, live (§3.1).
5. **Auto-start rule [change, Q2]**: start live on open only when all hold: the camera is online
   in the list; the page is connected; the home is not offline (outside); `navigator.connection
   ?.saveData` is not true; the page is visible. Otherwise the stage shows the matching message
   (Playbook §1) and the toggle reads "Watch live".

**Opened from the address** (a reload, or a link): `/watch#camera=<id>[&day=YYYY-MM-DD][&settings]`.
After the page connects, the overview mounts hidden and the camera view (or settings) opens for
that id and day; the same auto-start rule applies. If the id is not in the camera list: show the
overview, replace the address with `/watch`, and put the done/info notice on the overview "That
camera isn't in this home any more." (Overview notice, §14). If the date is in the future or not a
date, use today.

## 2. Now bar text

| Stage state | Left text | Toggle |
|---|---|---|
| Idle (nothing playing) | "Not playing" (muted) | "Watch live" (primary) |
| Live, connecting | "Connecting…" (muted) | "Stop live" (secondary) |
| Live | "● Live now" | "Stop live" |
| Past video, loading or playing | "Today, 15:02" then, once the length is known, "Today, 15:02 · 24 s video"; still recording: "Today, 15:02 · still recording" | "Watch live" |
| Day summary | "Sat 12 Dec · Day summary" | "Watch live" |
| Summary picture only | "Sat 12 Dec · Picture of the day" | "Watch live" |
| Camera offline / retired and offline | "<name> is offline" (muted) | "Watch live" disabled |
| Not connected | "Not connected" (muted) | "Watch live" disabled |
| Home offline (outside) | "The home is offline" (muted) | "Watch live" disabled |

Day words in the text: "Today", "Yesterday", else "Sat 12 Dec" (year added when not this year).
A disabled toggle always has its reason on screen: the left text and the stage message.

## 3. Live **[change, F-001, F-002]**

### 3.1 Start ("Watch live", or auto-start)
1. Cancel any open Delete confirm; clear the selected row (its drawer closes); stop the past video
   (newest request wins, as today).
2. Toggle → "Stop live" at once (so connecting can be cancelled). Now bar "Connecting…".
3. Stage: latest picture, dimmed; after 1 s without the first frame, message "Connecting to
   <name>…".
4. First frame: picture and message go; video shows with badge "● Live" and the full-screen
   button; now bar "● Live now"; polite live region "Live video from <name>."
5. Playback stays a little behind the newest frame, at most 30 s buffered (as today).

### 3.2 Stop ("Stop live")
Send "stop watching" at once; toggle → "Watch live" (focus stays on it); the stage shows the last
frame dimmed with the message "Pick a video below, or watch live." (no badge); now bar "Not
playing". Polite: "Live stopped."

### 3.3 Stops by itself (watchdog, as today)
| Cause | Stage message (title / line / button) | Now bar | Announce (assertive) |
|---|---|---|---|
| 20 s and no first frame | "<name> didn't start live video" / "Its connection may be weak. Try again in a moment." / "Try again" | "Live didn't start" | "<name> didn't start live video." |
| 8 s with no new frame | "Live stopped" / "No video from <name> for 8 seconds." / "Try again" | "Live stopped" | "Live stopped. No video from <name> for 8 seconds." |
| Connection lost | "Live stopped" / "The connection was lost. Live starts again when it's back." / no button | "Not connected" | (the banner announces) |

In each, the last frame is dimmed under the message and the badge is removed, so a frozen picture
never passes for live. "Try again" = §3.1.

### 3.4 Pauses by itself **[change, Q37]**
- Page hidden (`visibilitychange` → hidden: phone locked, other tab or app): send "stop watching"
  at once; remember "was live".
- Visible again, view still open: if "was live" and the auto-start conditions hold (except
  `saveData`), start live again (§3.1). If not, idle.
- Connection back after a loss while live: start live again the same way, unless the person
  picked something else meanwhile (a video, the summary, "Stop live"): picking forgets "was live",
  and the stage retries what it shows (critique 2, C2-12).
- Leaving the view (back, settings, tab close): stop (as today). Coming back from settings resumes
  live if it was live when settings opened.

### 3.5 Camera goes offline / comes online while open
- Goes offline while live: the watchdog ends it (§3.3, 8 s line); then the list update (§8) turns
  the stage message into the offline one.
- Comes online: the toggle enables; if the stage shows the offline message it changes to "<name> is
  back online" / "Watch live to see it now." No auto-start mid-visit.

### 3.6 Full screen (live only)
The on-picture button calls `requestFullscreen()` on the stage element (badge stays visible); where
only the video can go full screen (iPhone Safari), `video.webkitEnterFullscreen()`. Past videos use
the native controls' own full-screen button.

## 4. Play a past video **[change, F-002, F-005]**

1. Tap / Enter / Space on a row:
   - stop live if on (send "stop watching");
   - close any Delete confirm and drawer on another row;
   - the row becomes selected (`aria-current="true"`, " · Playing", drawer open). The row is not
     scrolled; it grows downward;
   - stage: the period's picture (or black), no badge until the first frame; after 1 s without the
     first frame, message "Loading the video…";
   - now bar: "<day>, 15:02".
2. Load as today (pieces sorted, first piece, codec, then chunks; play from the first chunk) with
   one change: before appending, set the media buffer's `timestampOffset` so the first piece starts
   at 0. The native controls then run 0:00 → the video's length, the same as the saved file.
3. First frame: badge "<day> 15:02" (no comma: "Today 15:02"); native controls on; polite "Playing
   the 15:02 video."
4. Length known (from the pieces' times, once the last piece's end is known; else when the video's
   `duration` is final): now bar adds " · 24 s video".
5. The buffer runs dry while playing (`waiting` event, over 1 s): small message "Loading…" (title
   only); gone on `playing`.
6. Ends (`ended`): end buttons on the last frame: "‹ Earlier video" (the next row down in the list,
   across hour groups, same day only) and "Later video ›" (the next row up). Both are hidden if
   the shown day is no longer the video's day. Hide a button
   when there is none. Pressing one = tapping that row (step 1), and if that row is outside the
   list's visible area it is scrolled into view (`block: "nearest"`). Native replay still works.
7. Another row tapped while loading: the newest request wins (as today); the old row's state is
   dropped silently.
8. Errors: the stage message for the cause (Playbook §1, "Past video" table) with "Try again" where
   it can help; the row stays selected; assertive announcement of the title.
9. A row that is still recording plays what exists so far (as today); now bar "· still recording".
   When it ends while playing, nothing jumps; the row updates on the next list read (§8).

**Day summary row**: same steps; the stage plays the summary video once (no loop, no autoplay on
open), muted, native controls; badge "Day summary". Without the video, the stage shows the summary
picture (`object-fit: contain`, no controls, no badge) and the now bar reads "<day> · Picture of the
day".

## 5. Row actions: Save, Share, Delete

All run on the selected row's drawer. A row can have one job at a time; its button is busy during
it. Jobs keep running if the person selects another row, changes day, or starts live; their message
line stays on their own row (if that row is on screen) and is also announced.

### 5.1 Save video **[change, F-021]**
1. "Save video" → "Saving…" (busy, disabled, same width). Row message (muted): "Getting the video
   ready: 0%", updated per piece fetched (pieces done ÷ all pieces, whole percent).
2. Build the file as today (join, start at 0:00), name `<camera>-<YYYY-MM-DD-HH-MM>.mp4`; hand it to
   the browser (download).
3. Done: button back to "Save video"; row message "✓ Saved to your downloads." (`--ok`) for 4 s;
   polite "The 15:02 video is saved to your downloads."
4. Failure: button back; row message "⚠ Couldn't save: <reason>. Try again." (stays until the next
   action on that row); assertive. Reasons: IA §5.
5. File memory freed after 60 s (as today).

### 5.2 Share **[change, Q27]**
Shown only where `navigator.canShare({ files: [a File of type video/mp4] })` is true.
1. "Share" → "Preparing…" (busy); row message "Getting the video ready: 40%".
2. Ready: the button becomes "Share now" (primary), focus moves to it; row message "Ready. Tap Share
   now." ; polite "The video is ready to share."
3. "Share now" → `navigator.share({ files: [file], title: "<camera> <day> 15:02" })`. On success or
   cancel ("AbortError": say nothing): button back to "Share", message cleared. Other errors: "⚠
   Couldn't share: <reason>. Try again."
4. The prepared file is kept 60 s; a second "Share" within that time skips to step 2.
5. Summary row: "Share" shares the picture and the video together (as today), in one step when both
   are already loaded, else through steps 1-3.

### 5.3 Summary actions
- "Save video" / "Save picture": download at once, names `<camera>-<YYYY-MM-DD>-recap.mp4|jpg` (as
  today); row message "✓ Saved to your downloads." 4 s.
- "Open picture": opens the picture in a new tab; its accessible name adds "(opens in a new tab)".

### 5.4 Delete (owner) **[change, F-010, F-018]**
1. "Delete" → the drawer's buttons are replaced by the confirm: "Delete this video everywhere? It
   can't be undone." + "Delete" (danger) + "Cancel" (quiet). Focus on "Cancel". The danger button
   is never under the first "Delete" (it sits after the sentence), so a double tap can't confirm.
2. "Cancel" or Escape: buttons back; focus on "Delete".
3. The confirm also closes (no delete) when: another row or live is picked, the day changes, the
   view closes, or the page disconnects.
4. "Delete" (danger): both buttons disabled; "Deleting…". Send the delete (agent on the home Wi-Fi,
   server outside; as today).
5. Success: stop the stage's video; remove the row (and its group if it was the last; update the
   hour bar, the caption count and the group count); stage shows the dimmed last frame with message
   "Video deleted." / "Pick another video, or watch live." (no buttons); now bar "Not playing";
   polite "Deleted the 15:02 video."; focus to the row that took its place (the next older one),
   else the next newer, else the empty-day panel's heading (`tabindex="-1"`). The summary is not
   reloaded (it rebuilds later at home, ARCHITECTURE).
6. Failure: back to the confirm, with the row message "⚠ Couldn't delete: <reason>. Try again."
   above its buttons; focus on "Cancel"; assertive.

## 6. Days **[change, F-007, F-019]**

| Action | Result |
|---|---|
| "‹" | day − 1 (midnight of day − 12 h in home time, as today, so DST days land right) |
| "›" | day + 1 (midnight of day + 36 h); disabled on today |
| Day label | opens the date picker (`input.showPicker()`; where missing, focus and click the input); `max` = today (home time); choosing a date goes there; picking a future date is impossible (max), a cleared value does nothing |
| "Today" (quiet, only off today) | go to today |

On any day change:
1. The address is replaced (`history.replaceState`): `&day=YYYY-MM-DD`, or no `day` for today.
2. Label updates at once. The list and hour bar become skeletons at once (the old day's rows are
   removed; no empty text before the answer). Any Delete confirm closes. Row jobs keep running.
3. The stage is not touched (live keeps going, a video keeps playing). A playing row is shown as
   selected only on its own day.
4. Periods query for the day, then (finished days) the summary query. The list renders when the
   periods answer arrives; the summary row is inserted above the first group when its answer
   arrives (the list does not move if the person has already scrolled: §8 anchoring).
5. Answers for a day that is no longer shown are dropped (newest request wins).
6. Scroll: the page scrolls so the day bar is at the top of the visible area if it was above it
   (phone: under the sticky stage), so the new day starts in view. Focus stays on the button used.

## 7. Hour bar and list

**Jump (tap or click)**: pointer x → hour = ⌊x ÷ bar width × 24⌋. If that hour has videos, go to
it; else to the nearest hour with videos (tie: the later hour). Scroll so that hour's heading sits
right under the sticky parts (`scrollIntoView({ block: "start" })` with `scroll-margin-top =
--stick-top`), smooth unless `prefers-reduced-motion`. Pointer jumps don't move focus.

**Drag**: `pointerdown` on the bar captures the pointer; while moving, jump instantly (no smooth) to
the hour under the finger; release ends. `touch-action: none` on the bar so the drag doesn't scroll
the page sideways or vertically.

**Keyboard**: the bar is one tab stop (`role="group"`, `aria-label="Jump to an hour"`), with a
roving `tabindex` over the hour buttons with videos (starting at the "in view" hour). Left / Right:
previous / next hour with videos; Home / End: first / last; Enter or Space: jump and move focus to
that hour's first row. Each hour button's name: "15:00, 4 videos".

**In-view marker**: an `IntersectionObserver` on the hour headings sets the underline on the hour
whose heading is the topmost one at or under `--stick-top`.

**`--stick-top`**: phone: the sticky stage block's height (a `ResizeObserver` keeps it right, e.g.
when the now bar wraps); desktop: the list head's height; landscape phone: 0.

**Show more**: "Show 14 more from 15:00" adds the rest of that hour in place; focus moves to the
first added row.

**Pictures**: a row's picture is fetched when the row comes within one screen height of view
(`IntersectionObserver`, `rootMargin: "100% 0px"`), through the shared picture cache
**[change: today every tile fetches at once]**.

## 8. Keeping up to date **[change, F-006]**

- **Camera** (name, online, retired): read from the overview's camera list, re-read every 20 s
  (already running) and at once on reconnect. The header status, h1, `document.title`, the toggle
  and the offline message follow it.
- **Day's list**: while today is shown and the page is visible, re-read every 20 s, and at once on
  reconnect and when the page becomes visible. Past days are read once per visit.
- **Merging a re-read** (by period id, never a full rebuild):
  - new periods are inserted in place; the hour bar and counts update;
  - "Recording now" rows become finished ones (length, Save) or "Cut short";
  - rows gone from the answer are removed; if it was the selected row, the stage shows "This video
    was deleted." / "Pick another video, or watch live." and the drawer closes;
  - selection, drawer, Delete confirm, row jobs and expanded "Show more" are kept;
  - **anchoring**: before the change, note the first row fully visible below `--stick-top` and its
    top offset; after it, scroll by the difference so that row stays put (Safari has no built-in
    scroll anchoring; set `overflow-anchor: none` on the list so other browsers don't do it twice).
- **Re-read fails** (connected): keep the list; after 2 failures in a row, caption right side reads
  "Couldn't update. Showing 14:02." (muted) until a read works.
- **Camera removed elsewhere** (gone from the list): stop live; a notice under the header (warn
  edge): "<name> was removed from this home." / "Its videos can't be opened from here any more." +
  quiet "‹ Cameras". Actions disabled.
- **Clock passes midnight (home time) while on today**: the shown day stays the same date, its label
  becomes "Yesterday", "›" enables, "Today" appears; refreshing of that day continues for 5 min (to
  close a video running across midnight), then stops.
- Relative times ("seen 3 h ago") tick every 30 s without a fetch.

## 9. Messages: where each kind goes **[change, F-003, F-004]**

| Kind | Where | Lasts | Announced |
|---|---|---|---|
| What the stage shows | now bar left text | while true | polite on change of kind (live started, playing, stopped) |
| Live and playback problems | stage message | until the next action | assertive |
| A row's progress / done / error | that row's message line | progress while running; done 4 s; error until the next action on that row | polite (done), assertive (error) |
| Settings saved / errors | beside the Save button / under fields | done 4 s; errors until fixed | polite / assertive |
| Connection | shared banner (SYSTEM §9) | while true | the banner's role |
| Home offline (outside) | home notice under the header | while true | polite once |

There is no catch-all status line. Messages never outlive their cause: a day change or a new
selection clears stage messages that belonged to the old one.

## 10. Settings screen (owner) **[change, F-008, F-009, F-010, F-020]**

### 10.1 Open and leave
1. "Settings" (header): stop live (remember it was on); push `#camera=<id>&settings`; show the
   settings screen (Blueprint §9), scroll to top, focus the h1, `document.title` = "<name> settings
   · homecam".
2. Back ("‹ <name>", gesture, browser back): the camera view shows again where it was (scroll, day,
   selection kept: it stayed mounted); focus on "Settings"; live resumes if it was on (§3.4).
3. Unsaved edits are kept while the page lives (per camera). The "Settings" button shows the badge
   "Not saved" while they wait; the settings h1 shows it too.

### 10.2 Edit
- The form opens with the saved values (or the waiting edits).
- "Between videos": choosing "A picture every" enables its field; "Nothing" disables it (value
  kept). "Where to keep its video": "Choose for this camera" shows the place checkboxes (pre-ticked
  with the home's current places the first time); "Same as the home" hides them (values kept).
- Any change: badge "Not saved", "Cancel" appears, "✓ Saved." hides at once.
- "Cancel": back to the saved values; badge and errors go; focus to the Name field.

### 10.3 Save
1. Checks in the browser, in order; on the first failure: show the error under that field (SYSTEM
   §5), focus it, send nothing:
   - Name empty after trimming: "⚠ Give the camera a name."
   - Name over 60 characters: "⚠ Use 60 characters or fewer."
   - Frames per second not a whole number 1-30: "⚠ Use a whole number from 1 to 30."
   - Keep before / after not a whole number 0-30: "⚠ Use a whole number from 0 to 30."
   - "A picture every" chosen and not a whole number 1-3600: "⚠ Use a whole number of seconds,
     from 1 to 3600."
   - "Choose for this camera" with nothing ticked: "⚠ Pick at least one place." (under the group;
     focus the first checkbox).
2. Send one camera-settings action as today, built from: the form's values for what it shows; the
   **stored** values for what it can't show or wasn't changed: audio; a continuous low-quality
   "between videos" setting while "Low-quality video" stays chosen; a height outside 480/720/1080
   while "<n>p (current)" stays chosen. "Nothing" sends no pictures between videos (as 0 today).
   "Same as the home" sends no own places (as today).
3. While sending: "Saving…", every field `disabled`.
4. Success: fields enabled with the saved values; "✓ Saved." beside the buttons for 4 s (polite
   "Settings saved."); badge and Cancel go; the h1 and the camera view's h1 and title use a new name
   at once. If the camera is offline: "✓ Saved. <name> gets them when it's back online." (6 s).
   Focus stays on Save.
5. Failure: "⚠ Couldn't save: <reason>. Your changes are still here; try again." beside the buttons
   (assertive); edits kept; focus on Save. Reasons: IA §5 (e.g. "Pick at least one place." from the
   home is shown as the group's error instead).

### 10.4 Disabled
Not connected, or the home offline (outside): Save disabled; above the buttons "Not connected. You
can save when the connection is back." / "The home is offline. You can save when it's back."
Editing stays allowed. Same for "Remove camera".

### 10.5 Remove camera
1. "Remove camera" → the confirm replaces it (Blueprint §9); focus on "Cancel".
2. "Cancel" / Escape → back; focus on "Remove camera".
3. "Remove" → both disabled, "Removing…". Send the remove (as today).
4. Success: leave both the settings and camera entries: `history.go(-2)` when both were pushed in
   this page; else `history.replaceState(null, "", "/watch")` and show the overview. On the
   overview: list re-read, focus on the first camera card, and the overview notice (§14) "<name> was
   removed." with line 2 "To bring it back, approve it again when it asks to join." Polite
   "<name> removed."
5. Failure: back to the confirm with "⚠ Couldn't remove: <reason>. Try again." above its buttons;
   focus on "Cancel".

## 11. Back and leaving

- "‹ Cameras", the back gesture, the browser's back: as today (`history.back()` → `popstate`):
  overview shows, scroll restored, focus on the opened card, list re-read; live stops; the view
  unmounts. If the view was opened from the address (no overview entry before it in this page),
  "‹ Cameras" does `history.replaceState(null, "", "/watch")` and shows the overview instead of
  going back out of the site.
- Back from settings returns to the camera view (§10.1).
- Running row jobs (Save, Share) are dropped when the view unmounts; nothing else happens.

## 12. Owner log in and log out inside the view **[change, F-012]**

- "Owner log in" (top bar, home Wi-Fi viewer): the log-in panel is part of the frame now (not the
  hidden overview); it opens at the top of `main` above the camera header, same panel and copy as
  on the overview (01-home Blueprint §3). After logging in: "Settings" and "Delete" appear in place;
  focus to the camera h1; polite "Logged in as the owner."
- Owner login ends (home Wi-Fi, key refused): the shared info banner (01-home Interaction §7);
  owner controls disappear; a Delete confirm or settings edits in progress are closed / kept as they
  are (edits stay in memory).
- "Log out" outside: the login screen replaces the page (as on the overview) and the address is
  replaced with `/watch`; after logging in again, the overview shows.
- "Log out" on the home Wi-Fi: owner controls disappear in place; if the settings screen is open,
  go back to the camera view.

## 13. Focus order and accessibility

Tab order: "homecam" → owner control(s) → (log-in panel fields) → "‹ Cameras" → "Settings" →
(home notice has no controls) → stage: on-picture buttons (Try again / end buttons / Full screen) →
native video controls → live toggle → "‹" → day label → "›" → "Today" → hour bar (one stop) → rows in
order; inside the selected row: the row button, then its drawer buttons → "Show more" buttons.

- h1 `tabindex="-1"` receives focus on open; the hour headings are `h3`; the list has the hidden h2.
- Rows: `<button>`; the playing one `aria-current="true"`; drawer buttons name their object where
  the label alone is vague: "Save video" → accessible name "Save the 15:02 video"; "Delete" →
  "Delete the 15:02 video"; "Share" → "Share the 15:02 video".
- The live toggle has no `aria-pressed` (its label changes).
- The stage message is not a live region itself; its texts go through the frame's polite /
  assertive regions (01-home Interaction §10), each message once.
- Escape closes, innermost first: the Delete confirm, the Remove confirm, the owner log-in panel.
- Reduced motion: no smooth scroll, no skeleton pulse; nothing on this screen autoplays except live
  video when it was asked for or auto-started (a video stream the person came to see).
- Every target ≥ `--tap` except the hour bar columns, whose function the list offers at full size
  (WCAG 2.5.8 "equivalent" exception), and which also accept dragging.

## 14. Changes outside this screen

| Where | Change | Why |
|---|---|---|
| Frame (`main.rs` area) | The owner log-in panel renders at the top of `main` for whichever screen shows, not inside the overview | F-012 |
| Overview (01-home) | Opening a card pushes `#camera=<id>` (was `#camera`); a load with that address opens the camera | Q21 |
| Overview (01-home) | New "Overview notice" slot above the camera grid (SYSTEM §16): ok tone with "<name> was removed." / info tone with "That camera isn't in this home any more."; quiet "OK" closes it; it also goes when the person opens a camera | F-010 |
| Frame | The camera view uses the frame's polite / assertive regions | F-003, F-013 |
| `shots.mjs` helpers | Find "Watch live" / "Stop live" instead of "Live"; "Settings" instead of "Camera settings"; "Save video" instead of "Save"; Delete now needs a row tap first, then "Delete", then the confirm's "Delete" | the script finds things by text |
