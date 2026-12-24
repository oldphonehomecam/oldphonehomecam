# Home overview

`/watch` before a camera is opened: the home, its health, owner jobs and the cameras. Follows
[SYSTEM.md](SYSTEM.md). The camera view is [02-camview.md](02-camview.md); the login from outside
is [03-login.md](03-login.md).

## Principles

- The page answers "is my home all right?" first: the home's name, one status card, then the
  cameras. Everything else is one tap further.
- Owner-only things are **hidden** for viewers, not disabled. The exception is a camera waiting to
  join: everyone sees it, because whoever just set it up needs to know it waits, and for whom.
- Disabled-with-a-reason is only for owners while the home or the connection is down.
- Updates never disturb: a re-read changes names, states and order in place; it never closes a
  fold, clears a form or moves focus.
- When the page can't reach the home, the last data stays and every live state turns "unknown",
  with the time it was seen. Nothing is removed.
- Connection problems go in the banner, never as red text in the content.

## Layout

One column, top to bottom:

| Zone | Who |
|---|---|
| Top bar: "Old Phone Home Cam"; right side by role (below) | everyone |
| Banner slot (connection problems only) | everyone, when not connected |
| Owner log-in panel (opened from the top bar) | home Wi-Fi viewer |
| h1: the home's name (wraps, never cut) | everyone |
| Status card, opens to details | everyone |
| Page notice: "<name> was removed." / "That camera isn't in this home any more." (SYSTEM §16) | after those events |
| Waiting notice: "Porch wants to join." / "Only approve a camera you just set up." + "Review" | owner, when a camera waits |
| Camera grid: approved online, approved offline (and retired), then waiting; each by name, case ignored | everyone |
| "Home settings" (h2) with the "Video kept" fold row | owner |

Top bar right: outside logged out: nothing (the login is the page); home Wi-Fi viewer: quiet
"Owner log in"; owner: "Owner" (muted) + quiet "Log out".

Several homes: one h1 "Your homes", then per home an h2 with its name and its own status card,
notice, grid and settings, sorted by name. `document.title` = "<home name> · Old Phone Home Cam" ("Your homes
· Old Phone Home Cam"; "Old Phone Home Cam" before the name is known).

Grid: phone `repeat(auto-fit, minmax(10.5rem, 1fr))`; from 40rem `repeat(auto-fill, minmax(16rem,
1fr))`. No paging or filter: a home has a handful of cameras.

**Camera card** (`<button>`, SYSTEM §6): 16:9 picture (`cover`); an age badge on it only when the
picture is over 10 min old; empty: "No picture yet" (never sent one, or failed) or "No picture
today" (none in 24 h). Name: one line, ellipsis, full name in `title` and the accessible name.
Status line: "● Online" / "● Offline · seen 3 h ago" ("Offline" if never seen) / "● Retired" / "○
Not known right now". Accessible name "<name>, online" etc.

**Waiting card** (a `<div>`, opens nothing): dashed `--border-strong` frame; a camera outline and
"New camera" in place of the picture; the name; warn badge "Waiting to join"; "Connected now" /
"Last seen 5 min ago". Owner: "Approve" (primary) and "Remove" (danger-secondary), full width,
side by side when wide. Viewer: "Waiting for the owner to approve."

## Status card

A `<button aria-expanded>` panel: dot, headline (`--fs-lg`), sub line (muted), "Details ▾" /
"Hide ▴". The first matching row wins:

| When | Dot | Headline | Sub line |
|---|---|---|---|
| Page opening, with what it saw last time | unknown | "Checking…" | "Showing what we saw 3 h ago." |
| Page not connected | unknown | "Not connected" | "Showing what we saw 3 h ago." |
| Health not answered yet | unknown | "Checking…" | "<k> of <n> cameras online" |
| Health failed, nothing known | unknown | "Couldn't check the home" | "Cameras below may still work. Trying again in a minute." + quiet "Try now" |
| Home offline (outside) | danger | "The home is offline" (in `--danger`) | "Last heard <ago> · cameras show again when it's back" |
| 1 problem | warn | the problem's headline | its short detail + " · checked <ago>" |
| 2+ problems | warn | "<N> things to check" | "<first headline> and <N-1> more · checked <ago>" |
| No problems | ok | "All good" | "<n> cameras online · checked <ago>" / "<k> of <n> cameras online · …" / "No cameras yet · …" / "1 camera waiting to join · …" (none approved yet) |

When the home is offline, its cameras' "is offline" problems are not counted. A failed reload after
a good one keeps the last answer and adds " · last check failed".

**Details** (inside the card, only in the DOM when open): each problem as dot + headline, detail,
what to do; or "Nothing to check.". Then a "More details ▾" fold: Connection ("Watching through the
server" / "Watching on the home Wi-Fi"), Home computer, Server link, Space at home ("173.6 GB free of
929.5 GB" / "Keeps 92.9 GB free. Video since Sun 13 Dec."), Space on the server (server only), Open
at home (links), then per camera: name, status ("Offline · seen <ago> (battery was 100%)"),
"Moved <ago> · picture <ago>"; last "Checked <ago>.". With the home offline, it starts with "From
the home's last report, 14:02 (12 min ago)."

| Problem | Headline | Detail | What to do | Short detail |
|---|---|---|---|---|
| home computer offline | "The home is offline" | "Last heard <ago> (<hh:mm>)." | "Check that the home computer is on and has internet. Cameras show again when it's back." | — |
| home disk full / almost full | "Space at home is full" / "…is almost full" | "The oldest video is being deleted to make room." / "<x> GB free." | "Keep video at home for fewer days in Video kept, or free up space on the home computer." | "Deleting the oldest video" / "<x> GB free" |
| server disk full / almost full | "Space on the server is full" / "…is almost full" | same | "Keep video on the server for fewer days in Video kept." | same |
| home not linked | "The home can't reach the server" | "Video waits at home and is sent when the link is back." | "Check the home's internet." | "Video waits at home" |
| pieces waiting | "<N> videos still to send to the server" | "The home sends them as fast as its internet allows." | "Nothing to do unless this number keeps growing; then check the home's internet." | "Sending" |
| camera offline | "<name> is offline" | "Last seen <ago>." (+ " Battery was <n>%.") | "Check that it's on, plugged in, and has the camera page or app open." | "Seen <ago>" |
| battery low | "<name>'s battery is low (<n>%)" | "It stops recording when the battery runs out." | "Plug it in." | "Plug it in" |
| camera hot | "<name> is hot" | "It records at lower quality to cool down." | "Move it out of the sun or away from heat." | "Recording at lower quality" |

## Behaviour

**Connect.** A browser that watched before shows what it saw last time at once (the homes, the
recap, a day's list of videos; kept for 7 days in local storage, words and numbers only, forgotten
on log-out), with every status as "Checking…", and reads it again behind: `web/src/cache.rs`. Else
`main` shows a skeleton of the real layout; "Connecting…" (muted) only after 1 s. Account and back
keeps the connection and the pictures; it closes after 2 minutes away. Failures: the banner; the page retries by itself (2 s doubling, up to 10 s
on the home Wi-Fi, 30 s outside). Cards render when the list arrives; the status card says
"Checking…" until Health answers.

**Keep up to date.** The camera list every 20 s, and at once after coming back from a camera, a
reconnect, an approval, a removal or a save. Health on connect, every 60 s while visible, when the
card opens, after a reconnect. Card pictures refresh when an online camera's is over 2 min old,
swapped when loaded (no flash). Relative times tick every 30 s without a fetch.

**Review** scrolls to the first waiting card and focuses its "Approve".

**Approve**: "Approving…", both disabled; then the camera becomes a normal card in its place with
"✓ Added.", focus on it, "Porch added." said. Until the camera comes back on its next try (the
list is read every 2 s, up to a minute) its status is "○ Joining…", never "Offline"; "✓ Added."
goes 4 s after. Failure: "⚠ Couldn't approve: <reason>. Try
again.", focus stays.

**Remove** (SYSTEM §15): "Remove Porch? It can ask to join again." + "Remove" + "Cancel"; focus on
Cancel; Escape cancels. Done: the card goes, "Porch removed." said, focus to the next waiting
card's Approve, else the next card. The confirm closes by itself if the camera is gone elsewhere.

Not connected or home offline: both disabled with "You can approve when the home is back online."
("…when the connection is back." when not connected).

**Video kept** (owner). Closed row, always from the **saved** setting: line 1 the places in the
order camera, home, server ("At home and on the server"); line 2 one part per place ("Cameras: 7
days, up to 8 GB each" · "Home: until space runs low" · "Server: 30 days"); warn badge "Not saved"
while edits wait, also when closed.

Open form: "Where to keep video" (hint "A camera can choose its own places in its settings."): "On
each camera" (In the camera's own storage.), "At home" (On the home computer.), "On the server" (A
copy outside the home, safe if the home computer breaks; only when the home has a server). A ticked
place shows "Keep for [ ] days" (empty = until space runs low; the oldest goes first) and, for
cameras, "Use at most [8] GB on each camera". Unticking hides the fields and keeps their values.
Footer: "Pictures and the list of what happened always go to the home and the server. This choice
is only about the video." Without a server: "This home has no server: video stays on the cameras or
at home."

- A stricter limit shows a warning before Save: "Saving deletes video older than 7 days at home."
  (…on the server, …on each camera); "Cameras may delete their oldest video to fit in 4 GB."
- Checks on Save, first failure wins, nothing sent: "⚠ Pick at least one place." (group); "⚠ Use a
  whole number of days, or leave it empty."; "⚠ Use at least 1 GB.".
- Saving: "Saving…", fields disabled. Done: the panel **stays open**, "✓ Saved." 4 s, badge and
  warning go. Failure: "⚠ Couldn't save: <reason>. Your changes are still here; try again."
- "Cancel" (only when changed) restores the saved values. Home offline / not connected: Save
  disabled with "The home is offline. You can save when it's back." / "Not connected. You can save
  when the connection is back."; editing stays allowed.

**Owner log in** (home Wi-Fi viewer). "Owner log in" opens a panel at the top of `main`, on any
screen (`aria-expanded` on the button): h2 "Owner log in", "The owner can approve new cameras and
choose where video is kept.", "Owner password", "Log in" + quiet "Cancel". Wrong tries and waits use
the login's words ([03-login.md](03-login.md)). Right: the panel closes, owner things appear,
"Logged in as the owner." said, focus on the h1; the key is kept 30 days. Cancel or Escape closes it
and returns focus to "Owner log in". A home with no owner password yet (the agent's `/api/me` says
`no_owner`) gets no form: h2 "No owner yet", "Until this home has an owner password, any device on
this Wi-Fi can add a camera, and nobody can change settings.", where to set it (the home computer,
`./install.sh password` in the folder it was installed from), and "Close" (focused).

**Log out.** Home Wi-Fi: forget the key; owner things go; "Logged out." said; focus to "Owner log
in"; no confirm. Outside: the server ends the login, then the login page. If that fails: "⚠ Couldn't
log out: <reason>. Try again." in the banner slot. A stored owner key that is refused: info banner
"Your owner login has ended. Log in again to make changes." with quiet "Log in" and "OK".

**Open a camera**: remember the scroll and the camera; push `#camera=<id>`. Back: the overview
(kept mounted, so folds and edits survive) comes back at the same scroll, focus on that card, and
the list is re-read at once.

## Connection states

| State | Banner | Main |
|---|---|---|
| Starting | none ("Connecting…" after 1 s, under the skeleton) | skeleton |
| First connect fails, home Wi-Fi | danger: "The home computer isn't answering. Trying again…" / "Check that it's on and connected to the Wi-Fi. This page updates by itself." | skeleton |
| First connect fails, outside | warn: "Can't reach the server right now. Trying again…" / "Check your internet. This page updates by itself." | skeleton |
| Lost | warn: "Connection lost. Reconnecting…" | stale |
| Lost, retry fails | home Wi-Fi danger: "The home computer isn't answering. Trying again…" / "Check that it's on. This page updates by itself when it's back."; outside: as the first failure | stale |
| Back | ok: "Connected again." for 3 s | fresh |

**Stale**: everything stays in place; card statuses become "○ Not known right now"; the status card
reads "Not connected" / "Showing what we saw 5 min ago." and its details start "What we saw 5 min
ago."; owner buttons disabled with their reason; cards still open.

## Empty cases

- No home on the account: under "Your homes", a panel "No home linked yet" / "Install Old Phone Home Cam on
  a computer at home and link it to this server. Its cameras will show here."
- A home with no cameras: the status card, then a panel "No cameras yet" / "Turn an old phone or
  laptop into a camera: open this app on it, at home, and choose “Use this device as a camera”." +
  secondary "Use this device as a camera" (→ `/camera`). Once there is a camera, a line under the
  grid keeps the way: "To add a camera, open this app on that device, at home, and choose “Use this
  device as a camera”." (the link → `/camera`).
- Every camera waits: no empty panel; the notice and waiting cards.

## Words and reasons

Notice: "Porch wants to join." / "2 new cameras want to join.". Error reasons in "Couldn't
<action>: <reason>.": home offline → "the home is offline"; not connected → "the connection was
lost"; owner login needed → "your owner login has ended; log in again"; anything else → the reply as
sent, first letter lower-case. Counts in numerals, singular for 1. Future times show as "just now".

## Accessibility

- Tab order: Old Phone Home Cam, owner control, (log-in panel), status card, (its details), Review, cards in
  grid order (in a waiting card: Approve, Remove), Video kept, its fields, Save, Cancel.
- Escape closes the innermost: the Remove confirm, then the owner log-in panel. Folds close with
  their own button.
- Two hidden live regions per page: polite (saved, added, removed, logged in/out)
  and assertive (errors); each message said once, not on every re-read.
- Status card's name: "Garage is offline. Seen 3 h ago, checked 1 min ago. Details".
- Every input has a visible label; hints and errors via `aria-describedby`. Nothing depends on
  hover.
