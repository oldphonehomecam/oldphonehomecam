# Home overview

> **Redesigned 2026-12-27.** Where this file and [10-redesign.md](10-redesign.md) differ, 10-redesign.md is the page.

`/watch` before a camera is opened: the home, its health, owner jobs and the cameras. Follows
[SYSTEM.md](SYSTEM.md). The camera view is [02-camview.md](02-camview.md); the login from outside
is [03-login.md](03-login.md).

## Principles

- The page answers "is my home all right?" at a look: the bell beside the home's name counts what
  needs a look, and an offline camera is red in the grid. When all is well, nothing says so and the
  cameras come sooner. Everything else is one tap further.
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
| h1: the home's name (wraps, never cut), and the bell | everyone |
| Page notice: "<name> was removed." / "<name> is in <place> now." / "That camera isn't in this home any more." (SYSTEM §16) | after those events |
| Waiting notice: "Porch wants to join." / "Only approve a camera you just set up." + "Review" | owner, when a camera waits |
| Computer notice: "Office PC wants to join as another home computer." / "Let it in only if it shows the code **4821**." + "Let it in" and "No" | owner, when one asks |
| Place question (below) | owner, for a cloud camera just added from another Wi-Fi |
| h2 "Cameras", how many are online under it, and "+" (owner: "Add camera", the only place for it) | everyone, with a camera |
| Camera grid: approved online, approved offline (and retired), then waiting; each by name, case ignored | everyone |

Top bar right: outside logged out: nothing (the login is the page); home Wi-Fi viewer: quiet
"Owner log in"; owner: "Settings" ([09-settings.md](09-settings.md)), which has "Log out" (in the
Android app, a cloud home's is its own tab).

`document.title` = "<home name> · Old Phone Home Cam" ("Your cameras · Old Phone Home Cam" with
none or several).

**Several homes** are not the usual case. With one, nothing on any page is about homes: no switch,
no "add a home", no "delete this home"; only its name, as the title. A home is one place, one Wi-Fi.
With several: h1 "Your cameras", then per home an h2 with its name and its own bell, notices, how
many are online, "+" and grid, the one the account had first on top. All on one page, so no camera
is hidden behind a switch; `?site=<home>` (the daily email's link) scrolls down to that home.

**The place question.** The server can't see a Wi-Fi's name, but it sees that a camera just added
comes from another internet connection than the rest of its home. That may also be a phone on mobile
data, so it asks, once, for a day at most: "Garage is on another Wi-Fi than your other cameras." /
"Is it in another place?" + "No, same place" and "Yes, another place", which asks "What do you call
that place?" and makes that home. When the account has a home on that same Wi-Fi: "It's on the same
Wi-Fi as Beach house. Is it there?" + "Yes, in Beach house". It shows in the "Add a camera" window
after pairing and on this page. The camera moves with its videos and is back online in about 2 s. A
wrong answer is put right in the camera's settings, under Place ([09-settings.md](09-settings.md)).

Grid: phone `repeat(auto-fit, minmax(10.5rem, 1fr))`; from 40rem `repeat(auto-fill, minmax(16rem,
1fr))`. No paging or filter: a home has a handful of cameras.

**Camera card** (`<button>`, SYSTEM §6): 16:9 picture (`cover`); an age badge on it only when the
picture is over 10 min old; empty: "No picture yet" (never sent one, or failed) or "No picture
today" (none in 24 h). Name: one line, ellipsis, full name in `title` and the accessible name.
Status line: "● Online" / "● Retired" / "○ Not known right now". Accessible name "<name>, online"
etc.

**Offline** can't be missed: `--danger` border, the last picture in grey under the scrim with a
crossed-out camera and "Offline" over it (no age badge), and a `--danger` status line that says
since when: "● Last seen 3 h ago" / "● Not seen yet", or "● The home is offline". A retired camera
that's off keeps the plain look.

**Under "Cameras"**: "All online. Tap one to watch it live." / "3 of 4 online. Tap one to watch it
live." / "All offline. Tap one to see its videos." / "The home is offline. Live video waits until
it's back." Retired cameras aren't counted. With no camera yet, "+ Add camera (QR)" is in the empty
panel instead of the "+".

**Waiting card** (a `<div>`, opens nothing): dashed `--border-strong` frame; a camera outline and
"New camera" in place of the picture; the name; warn badge "Waiting to join"; "Connected now" /
"Last seen 5 min ago". Owner: "Approve" (primary) and "Remove" (danger-secondary), full width,
side by side when wide. Viewer: "Waiting for the owner to approve."

## Notifications

**The bell** (`aria-haspopup="dialog"`, 44 px, in the page and not the top bar: the Android app has none, and
each home has its own) shows a count of what needs a look now: `--danger` when the home or a camera
is offline, else `--warn`; none when all is well or the page isn't connected. Its name says the first:
"Notifications: Garage is offline and 1 more". A notification goes when its problem does; there is
nothing to dismiss.

It opens a drawer from the right, over the page (a modal `<dialog>`, up to 26rem, always leaving a
strip of the dimmed page; it slides in unless motion is reduced). Its X, a tap beside it, Escape and
the phone's back gesture close it and stay on the page; focus goes back to the bell. In it: h2
"Notifications", the home's name when there are several, "Checked <ago>.", then each problem as dot + headline (red when offline), detail,
what to do. Before them, or in their place:

| When | Dot | Headline | Line |
|---|---|---|---|
| Page opening, with what it saw last time | unknown | "Checking…" | "Showing what we saw 3 h ago." |
| Page not connected | unknown | "Not connected" | "Showing what we saw 3 h ago." |
| Health not answered yet | unknown | "Checking…" | |
| Health failed, nothing known | unknown | "Couldn't check the home" | "The cameras may still work. Trying again in a minute." + quiet "Try now" |
| No problems | ok | "All good" | "Nothing to check." |

When the home is offline, its cameras' "is offline" problems are not counted. A failed reload after
a good one keeps the last answer and adds "The last check failed."

Then a "More details ▾" fold: Connection ("Watching over the internet" / "Watching on the home
Wi-Fi"), Home computer, Server link, Space at home ("173.6 GB free of 929.5 GB" / "Keeps 92.9 GB
free. Video since Sun 13 Dec."), Cloud storage, Open at home (links), then per camera: name, status
("Offline · seen <ago> (battery was 100%)"), "Moved <ago> · picture <ago>". With the home offline, it
starts with "From the home's last report, 14:02 (12 min ago)."

| Problem | Headline | Detail | What to do |
|---|---|---|---|
| home computer offline | "The home is offline" | "Last heard <ago> (<hh:mm>)." | "Check that the home computer is on and has internet. Cameras show again when it's back." |
| home disk full / almost full | "Space at home is full" / "…is almost full" | "The oldest video is being deleted to make room." / "<x> GB free." | "Keep video at home for fewer days in Settings, under Video kept, or free up space on the home computer." |
| server disk full / almost full | "Space on the server is full" / "…is almost full" | same | "Keep video on the server for fewer days in Settings, under Video kept." |
| home not linked | "The home can't reach the server" | "Video waits at home and is sent when the link is back." | "Check the home's internet." |
| main computer of several off | "The main computer, <name>, is off" | "Last heard <ago>. <name> took over." | "Turn it on again: it catches up and goes on by itself." |
| spare computer off | "The spare computer, <name>, is off" | "Last heard <ago>. Without it, nothing takes over if the main one stops." | "Check that it's on and on the home Wi-Fi." |
| pieces waiting | "<N> videos still to send to the server" | "The home sends them as fast as its internet allows." | "Nothing to do unless this number keeps growing; then check the home's internet." |
| camera offline | "<name> is offline" | "Last seen <ago>." (+ " Battery was <n>%.") | "Check that it's on, plugged in, and has the camera page or app open." |
| battery low | "<name>'s battery is low (<n>%)" | "It stops recording when the battery runs out." | "Plug it in." |
| camera hot | "<name> is hot" | "It records at lower quality to cool down." | "Move it out of the sun or away from heat." |

## Behaviour

**Connect.** A browser that watched before shows what it saw last time at once (the homes, the
recap, a day's list of videos; kept for 7 days in local storage, words and numbers only, forgotten
on log-out), with every status as "Checking…", and reads it again behind: `web/src/cache.rs`. Else
`main` shows a skeleton of the real layout; "Connecting…" (muted) only after 1 s. Settings and back
keeps the connection and the pictures; it closes after 2 minutes away. Failures: the banner; the page retries by itself (2 s doubling, up to 10 s
on the home Wi-Fi, 30 s outside). Cards render when the list arrives.

**Keep up to date.** The camera list every 20 s, and at once after coming back from a camera, a
reconnect, an approval, a removal or a save. Health on connect, every 60 s while visible, when the
bell opens, after a reconnect. Card pictures refresh when an online camera's is over 2 min old,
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

**Owner log in** (home Wi-Fi viewer). "Owner log in" opens a panel at the top of `main`, on any
screen (`aria-expanded` on the button): h2 "Owner log in", "The owner can approve new cameras and
choose where video is kept.", "Owner password", "Log in" + quiet "Cancel". Wrong tries and waits use
the login's words ([03-login.md](03-login.md)). Right: the panel closes, owner things appear,
"Logged in as the owner." said, focus on the h1; the key is kept 30 days. Cancel or Escape closes it
and returns focus to "Owner log in". A home with no owner password yet (the agent's `/api/me` says
`no_owner`) gets no form: h2 "No owner yet", "Until this home has an owner password, any device on
this Wi-Fi can add a camera, and nobody can change settings.", where to set it (the home computer,
`./install.sh password` in the folder it was installed from), and "Close" (focused).

A stored owner key that is refused: info banner
"Your owner login has ended. Log in again to make changes." with quiet "Log in" and "OK".

**Open a camera**: remember the scroll and the camera; push `#camera=<id>`. Back: the overview
(kept mounted, so folds and edits survive) comes back at the same scroll, focus on that card, and
the list is re-read at once.

## Add a Wi-Fi camera

In the "Add a camera" window on the home's own page (owner; the server's page doesn't offer it, since a
camera's login never leaves the home): "Have a Wi-Fi camera, or a recorder with cameras?" + "Add a Wi-Fi
camera". One thing per step, each with "Back":

1. **"Wi-Fi cameras at home"**: "Looking for cameras on your home Wi-Fi…" (3 s), then the ones that
   answered, name and address, "Added already" ones off; none: "No camera answered. Some don't until ONVIF is
   turned on in their own app. You can also type its address below." "Look again". Always: "Camera address",
   "Next".
2. **Its name or address**: "User name", "Password", "Show password", "Connect" ("Connecting…", up to half a
   minute). The hint says it's the camera's own login, that some need one made in their app first, and that
   it's kept on the home computer only. What was typed stays after an error.
3. **"This is what it sees"**: its picture now, "Camera name", "Add camera". A recorder: "Which ones to
   record", each with its picture, "Record it" and a name; "Add 3 cameras".
4. "✓ Front door added", "Done". The owner added it, so there is nothing to approve.

| It gives no video because | Words |
|---|---|
| the login was refused | "The camera refused this user name or password. Many cameras lock for a while after a few wrong tries." |
| nothing answers | "Nothing answers at this address. Check that the camera is on, and on your home Wi-Fi." |
| it answers without video | "The camera answers but gives no video. If its own app has a setting called RTSP or ONVIF, turn it on. Cameras that work only through their maker's cloud can't be added." |

The same words are in the camera's settings, under "Wi-Fi camera" ("At 192.168.1.30. The home computer
records it."), with "Change its login": a recorder's other cameras get the new one too.

## Connection states

| State | Banner | Main |
|---|---|---|
| Starting | none ("Connecting…" after 1 s, under the skeleton) | skeleton |
| First connect fails, home Wi-Fi | danger: "The home computer isn't answering. Trying again…" / "Check that it's on and connected to the Wi-Fi. This page updates by itself." | skeleton |
| First connect fails, outside | warn: "Can't reach the server right now. Trying again…" / "Check your internet. This page updates by itself." | skeleton |
| Lost | warn: "Connection lost. Reconnecting…" | stale |
| Lost, retry fails | home Wi-Fi danger: "The home computer isn't answering. Trying again…" / "Check that it's on. This page updates by itself when it's back."; outside: as the first failure | stale |
| Back | ok: "Connected again." for 3 s | fresh |
| Home Wi-Fi, and another of the home's computers answers | goes to its page; until it has taken over, that says "One moment…" and opens by itself | — |

**Stale**: everything stays in place; card statuses become "○ Not known right now"; the bell loses its
count and its drawer starts "Not connected" / "Showing what we saw 5 min ago."; owner buttons disabled with their reason; cards still open.

## Empty cases

- Nothing on the account yet: "Add your first camera" with "Add camera" (it makes the home behind it,
  named "Home", and opens the pairing window), and a fold "Have a home computer?". An account that
  can't: "No cameras yet" / "Install Old Phone Home Cam on a computer at home and link it to this
  server. Its cameras will show here."
- A home with no cameras: a panel "No cameras yet" / "Turn an old phone or
  laptop into a camera: open this app on it, at home, and choose “Use this device as a camera”." +
  secondary "Use this device as a camera" (→ `/camera`). On the home's own page also "You can also add a
  Wi-Fi camera you have." with "Add camera" for the owner, or "To add a Wi-Fi camera you have, log in as
  the owner.". Once there is a camera, a line under the
  grid keeps the way: "To add a camera, open this app on that device, at home, and choose “Use this
  device as a camera”." (the link → `/camera`).
- Every camera waits: no empty panel; the notice and waiting cards.

## Words and reasons

Notice: "Porch wants to join." / "2 new cameras want to join.". Error reasons in "Couldn't
<action>: <reason>.": home offline → "the home is offline"; not connected → "the connection was
lost"; owner login needed → "your owner login has ended; log in again"; anything else → the reply as
sent, first letter lower-case. Counts in numerals, singular for 1. Future times show as "just now".

## Accessibility

- Tab order: Old Phone Home Cam, owner control, (log-in panel), bell, Review, "+", cards in
  grid order (in a waiting card: Approve, Remove).
- Escape closes the innermost: the Remove confirm, then the owner log-in panel. Folds close with
  their own button.
- Two hidden live regions per page: polite (saved, added, removed, logged in/out)
  and assertive (errors); each message said once, not on every re-read.
- Every input has a visible label; hints and errors via `aria-describedby`. Nothing depends on
  hover.
