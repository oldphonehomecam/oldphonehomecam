# Settings

> **Redesigned 2026-12-27.** Where this file and [10-redesign.md](10-redesign.md) differ, 10-redesign.md is the page.

`/settings`: everything that can be changed, in one page. `/account` is the same page (the Android
app's tab opens it, and older links). Follows [SYSTEM.md](SYSTEM.md). Code: `web/src/watch/prefs.rs`
(the page, the home, its cameras), `account.rs` (the account), `settings.rs` (a camera's form, Video
kept).

## Principles

- The home page is for watching; what is set once lives here. A problem on the home page that a
  setting fixes says where: "in Settings, under Video kept".
- One row per setting: its name, **how it is set now**, and what to do. Nothing has to be opened to
  read it.
- A row is one of three: it opens to a form ("Change ▾"), does one thing (a button), or is a switch.
- It shares the cameras' connection and what they last saw: going there and back is immediate.
- Rows for what isn't possible here aren't shown (no email without a server that sends it, no
  password row on a server that can't change it, no account on the home's own page).

## Layout

"‹ Cameras" (not in the Android app's cloud tab: it has tabs), h1 "Settings". With several
homes, the first two parts come once per home, under its name ("Cameras in <home>").

| Part (h2) | Rows | Where |
|---|---|---|
| the home's name | Name and time zone · Video kept · Daily recap by email · Home computer · with several homes, Delete this home | cloud; on the home Wi-Fi only Video kept |
| Cameras | one per camera: dot, name, "Offline · seen 3 h ago" in red when it is, "1080p · 15 frames a second", then › to its settings; none is added here (the home page's "+" does): with none, "No cameras yet. Add the first one" goes there; "Waiting to join" + "Review" (to the home page: approved with its picture) | everywhere |
| Account | email, plan, what it used; 12-hour clock · Password · Other devices ("Log out others") · This device ("Log out") | cloud; on the home Wi-Fi "Owner" with only This device |
| Your data | Download my data · Delete my account; links to the privacy policy and the terms | cloud |

Not logged in: the login page ([03-login.md](03-login.md)) in its place; on the home Wi-Fi, the
"Owner log in" panel.

## Behaviour

**A camera's settings** open over the list with their own address (`/settings#camera=<id>`) and
history entry; Back returns to the list, where it was, focus on that row. They are the same form as
from the camera ([02-camview.md](02-camview.md)), whose Back goes to the camera.

**12-hour clock** (a switch, off at first). Off: "Off. Times show as 14:05."; on: "Times show as 2:05 PM, in
the daily recap too." One choice for the account: its pages, its home computers' own page and recaps, the
recap video and its email. Pages already open elsewhere follow when they next read the homes. A time
and its AM or PM never break over two lines (`proto::time_words`); a whole hour on a chart or over a
list is short ("6 PM"). A home without an account keeps 24 hours. Pictures and videos already made
keep the times drawn on them.

**Password.** The one used now, and a new one (8 characters or more). Done: every other login ends
and pages open there close; cameras keep recording (they prove themselves with their own key), and a
linked home computer gets it at once. "Log out others" does the same without a new password.

**Home computer.** "Connected.", "Offline." or "None. Cameras record straight to the cloud."; opens
to "Make a setup token", shown once, with a warning when it replaces a linked computer's.

**Home computers** (only with several; one row each, under Video kept). Name; line: "Main computer" /
"Main computer, not in charge now" / "In charge while the main one is away" / "Spare", then "copy up to
date" or "copying, 243 to go", and its free space; off: "Offline · Last heard 3 h ago". A spare's
row opens to "Make it the main computer" and "Take it out" (danger-secondary), and says that it keeps its
videos. The main one can't be taken out: another is made the main first.

**Place** (in a camera's settings, with several homes): "This camera is in" and the homes, or
"Another place…", which asks its name. Its videos move with it. Only for cameras that record to the
cloud: a home computer's cameras are on its Wi-Fi. A home without a home computer goes away when its
last camera moves out and nothing is left in it. There is no "add a home": another place starts with
a camera in it ([01-home.md](01-home.md), the place question).

**Deleting** a home: the row opens to the sentence that names it, "Delete home" and "Cancel". The
account: also type DELETE.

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
