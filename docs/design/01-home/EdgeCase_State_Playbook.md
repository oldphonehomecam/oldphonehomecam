# Home overview: states and edge cases

Every state of the screen, what shows, and what the person can do. Tokens and patterns:
[SYSTEM.md](../SYSTEM.md). Copy is exact; `<…>` is filled in. Times follow SYSTEM §11.

## 1. Page connection

| State | Banner (under the top bar) | Main area | Top bar right |
|---|---|---|---|
| Starting, under 1 s | none | skeleton (below) | empty |
| Starting, over 1 s | none | skeleton + "Connecting…" (`--fs-sm` muted, under the skeleton title) | empty |
| First connect fails, home Wi-Fi | danger: "The home computer isn't answering. Trying again…" / line 2: "Check that it's on and connected to the Wi-Fi. This page updates by itself." | skeleton stays (no "Connecting…") | empty |
| First connect fails, outside | warn: "Can't reach homecam right now. Trying again…" / line 2: "Check your internet. This page updates by itself." (the error text goes to the console; critique 2 of the camera view, C2-16) | skeleton stays | empty |
| Outside, not logged in | none | the login screen (03-login) | empty |
| Connected | none | the home(s) | by role |
| Connection lost (was connected) | warn: "Connection lost. Reconnecting…" | last data in stale mode (§2) | unchanged |
| Lost, and the first retry fails, home Wi-Fi | danger: "The home computer isn't answering. Trying again…" / line 2: "Check that it's on. This page updates by itself when it's back." | stale mode | unchanged |
| Lost, and the first retry fails, outside | warn: "Can't reach homecam right now. Trying again…" / line 2: "Check your internet. This page updates by itself." (the error text goes to the console; critique 2 of the camera view, C2-16) | stale mode | unchanged |
| Back after a loss | ok: "Connected again." for 3 s, then the banner goes | fresh data; stale mode ends | unchanged |

The banner never shows "connecting" on a normal start. `<error text>` is the raw reason in
brackets, kept only as a hint for the owner; the sentence before it must make sense alone.

**Skeleton** (same sizes as the real layout, `--surface-2`, pulse per SYSTEM §10): a 12rem × 30 px
bar for the title; a status card block (full width × 76 px); two card blocks (phone: two columns,
desktop: three) with a 16:9 picture area and two text bars (60% and 40% wide).

## 2. Stale mode (the page can't reach the home) **[F-004]**

Entered when the connection is lost; left on the first successful list read.

- Everything stays where it was; nothing is removed or reordered.
- Every camera card's status becomes the unknown ring + "Not known right now". Pictures stay;
  their age badge shows when older than 10 min, as usual.
- Status card: unknown ring; headline "Not connected"; sub line "Showing what we saw at
  <hh:mm>." (time of the last successful list read). Details still open, with a first line
  "From <hh:mm>, before the connection was lost."
- Waiting notice and waiting cards stay; their buttons are disabled with "You can approve when
  the connection is back."
- Video kept: Save disabled with "Not connected. You can save when the connection is back."
- Cards still open the camera view (it shows its own state).

## 3. Status card headline and sub line

Rules applied top to bottom; the first match wins. "Problems" are Health's problem list (data
unchanged); "home offline" is the agent-offline problem.

| # | When | Dot | Headline | Sub line |
|---|---|---|---|---|
| 1 | Page not connected | unknown | "Not connected" | "Showing what we saw at 14:02." |
| 2 | Health not answered yet | unknown | "Checking…" | "<k> of <n> cameras online" from the list (or nothing if no cameras) |
| 3 | Health query failed, nothing known | unknown | "Couldn't check the home" | "Cameras below may still work. Trying again in a minute." + quiet button "Try now" inside the card (stops the toggle; reloads Health) |
| 4 | Home offline (outside) | danger | "The home is offline" | "Last heard <ago> · cameras show again when it's back" |
| 5 | 1 problem | warn | the problem's headline (IA §5), e.g. "Garage is offline" | its short detail + " · checked <ago>", e.g. "Seen 3 h ago · checked 1 min ago" |
| 6 | 2 or more problems | warn | "<N> things to check" | "<first headline> and <N-1> more · checked <ago>" |
| 7 | No problems | ok | "All good" | "<n> cameras online · checked <ago>" if all are online (approved, not retired), else "<k> of <n> cameras online · checked <ago>"; with no approved cameras: "No cameras yet · checked <ago>" |

- Row 4 hides every "<camera> is offline" problem from the count and the list (they follow from
  the home being offline); other problems still list under it in the details.
- Row 3 when Health answered before and a later reload fails: keep the last answer and add
  " · last check failed" to the sub line; no other change.
- "checked <ago>" uses the Health measurement time; for an offline home (row 4) the details use
  the last report time (Blueprint §4).

## 4. Camera card

| State | Picture area | Status line |
|---|---|---|
| Picture loading | skeleton, no text | from the list |
| Picture loaded, under 10 min old | picture | from the list |
| Picture loaded, 10 min to 24 h old | picture + age badge "<ago>" | from the list |
| No picture in the last 24 h, camera has sent pictures before (Health's "last picture" is a time) | "No picture today" | from the list |
| Never sent a picture (Health's "last picture" is never), or Health not known yet | "No picture yet" | from the list |
| Picture failed to load | "No picture yet" | from the list |
| Online | — | ok dot + "Online" |
| Offline | — | off dot + "Offline · seen <ago>" (or "Offline" if never seen) |
| Retired (Health says retired) | — | off dot + "Retired" (it is not a problem; sorts with offline) |
| Unknown (stale mode) | — | ring + "Not known right now" |
| Home offline (outside) | — | off dot + "Offline" (the server says so); still opens |

## 5. Video kept

| State | Shows |
|---|---|
| Closed, saved | title, line 1 places, line 2 limits (Interaction §6) |
| Closed, unsaved edits | the same + "Not saved" badge |
| Open, unchanged | form with saved values; Save; no Cancel |
| Open, changed | Cancel appears; badge on the row; warning strip if a limit got stricter |
| Nothing ticked + Save | "⚠ Pick at least one place." under the group, `--danger`, focus first checkbox, nothing sent **[F-003]** |
| Bad number + Save | error under that field (Interaction §6) |
| Saving | Save "Saving…", fields disabled |
| Saved | panel stays open, "✓ Saved." 4 s, row text updated **[F-001, F-002]** |
| Save failed | "⚠ Couldn't save: <reason>. Your changes are still here; try again." |
| Not connected / home offline | Save disabled + the line from Interaction §6 / §2 |
| Home without a server | no "On the server" row; footer: "This home has no server: video stays on the cameras or at home." |

## 6. Empty and small cases **[F-016]**

| Case | Shows |
|---|---|
| No home on the account (server) | under h1 "Your homes": empty panel, title "No home linked yet", text "Install the homecam program on a computer at home and link it to this server. Its cameras will show here." No button. |
| A home with no cameras at all | status card (row 7: "All good" / "No cameras yet · checked …") then empty panel: title "No cameras yet", text "Turn an old phone or laptop into a camera: open this app on it, at home, and choose “Use this device as a camera”.", secondary button "Use this device as a camera" → `/camera` |
| A home where every camera waits | no empty panel. Owner: notice + waiting cards. Viewer: waiting cards with "Waiting for the owner to approve." |
| One approved camera | one card; on a phone it takes the full width (auto-fit) |
| No problems and nothing waits | status card "All good", no notice |
| Viewer on the home Wi-Fi | no notice, no Home settings; waiting cards without buttons |

## 7. Approve / Remove

| State | Card shows |
|---|---|
| Waiting, owner | badge, seen line, Approve, Remove |
| Approving | "Approving…", both disabled |
| Approved | becomes a camera card with "✓ Added." for 4 s |
| Approve failed | "⚠ Couldn't approve: <reason>. Try again." |
| Confirm remove | "Remove Porch? It can ask to join again." + Remove (danger) + Cancel |
| Removing | "Removing…", disabled |
| Removed | card gone, live "Porch removed." |
| Remove failed | confirm again with "⚠ Couldn't remove: <reason>. Try again." |
| Not connected / home offline | buttons disabled + "You can approve when the home is back online." (stale: "…when the connection is back.") |

## 8. Overflow and stress

- **Long camera name** (e.g. 65 characters): card name one line with ellipsis; full name in
  `title` and the accessible name; in Health details and in the notice it wraps. The notice with
  one name: "<name> wants to join." wraps freely.
- **Long home name**: the h1 wraps; never truncated.
- **Many cameras** (20+): the grid grows; no paging, no filter (the list is a home's cameras, not
  a feed). The notice keeps "Review" reachable at the top.
- **Many waiting cameras** (5+): the notice reads "5 new cameras want to join."; cards as usual.
- **Many problems** (10+): the status card headline "10 things to check"; details list them all
  (no cap).
- **Several homes**: Blueprint §1. Each home's status card is independent.
- **Many addresses under "Open at home"**: one per line, `overflow-wrap: anywhere`.
- **Big numbers**: sizes "1,234.5 GB"; day fields accept up to 5 digits (no upper limit in the
  data; wider values scroll inside the field).
- **Clock skew / future times**: any time in the future shows as "just now".

## 9. Role variations

See IA §4. Rule: owner-only things are **hidden** for viewers (not disabled), except where a
viewer needs to know something is happening (a waiting camera: shown, without buttons).
Disabled-with-reason is only for owners while the home or the connection is down.

## 10. Text expansion and locale

English only today. Leave room for +40%: buttons grow and stay one line (in narrow cards they
are already full width); the notice's button drops under the text under 360 px; headlines and
sub lines wrap. Dates and clock times in the home's time zone (as today).
