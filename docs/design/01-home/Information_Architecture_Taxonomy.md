# Home overview: information architecture and words

The data model is unchanged (homes, cameras with online / waiting / retired, Health with its
problems and report, Keep with places and day limits). This file fixes how each thing is named and
where it is disclosed.

## 1. Objects and how they relate

```
Page (/watch)
├─ Connection          (one per page)  → banner when not connected; mode in More details
├─ Owner state         (one per page)  → top bar right
└─ Home  ×1..n
   ├─ Health           → status card (summary) → details (problems, More details)
   ├─ Cameras
   │   ├─ approved     → camera card → camera view (02-camview)
   │   └─ waiting      → waiting card (+ owner notice)
   └─ Video kept (Keep)→ Home settings row → form (owner)
```

A camera's own settings (name, quality, its own places) live in the camera view, not here.

## 2. Labels: old → new

| Today | New | Where |
|---|---|---|
| "Watch" (h1) | the home's name; "Your homes" with several | page title |
| "through the server" | "Watching through the server" | More details → Connection |
| "on the home network (from the agent)" | "Watching on the home Wi-Fi" | More details → Connection |
| "connecting…" (red) | "Connecting…" (muted, after 1 s) | under the skeleton |
| "connection lost: reconnecting…" | "Connection lost. Reconnecting…" | banner |
| "the home's agent is not answering: trying again" | "The home computer isn't answering. Trying again…" | banner |
| "<error> (trying again)" | "Can't reach homecam right now. Trying again…" + "(<error>)" | banner |
| "Owner" (fold) | "Owner log in" (button) / "Owner" + "Log out" | top bar |
| "Health" / "Health: all good" / "Health: N things to check" | status card: "All good" / problem headline / "N things to check" | status card |
| "Agent" | "Home computer" | More details |
| "Server" | "Server link" | More details |
| "Home disk" | "Space at home" | More details |
| "(keeps 92.9 GB free) · video since …" | "Keeps 92.9 GB free. Video since Sun 13 Dec." | More details, second line |
| "Server disk" | "Space on the server" | More details |
| "At home" (URLs) | "Open at home" | More details |
| "Camera / Now / Last movement / Last picture" (table) | per camera: name; status line; "Moved <ago> · picture <ago>" | More details → Cameras |
| "offline · battery 100%, charging" | "Offline · seen <ago> (battery was 100%)" | More details → Cameras |
| "waiting for approval" | "Waiting to join" | badge, More details |
| "Measured now." | "Checked just now." | More details footer; "checked …" in the status sub line |
| "New cameras want to join (only approve ones you just set up)" | "Porch wants to join." + "Only approve a camera you just set up." | notice |
| "· online now" | "Connected now" / "Last seen <ago>" | waiting card |
| "Approve" / "Remove" | "Approve" / "Remove" (+ confirm "Remove <name>? It can ask to join again.") | waiting card |
| "Video kept: at home and on the server" | "Video kept" + "At home and on the server" + limits line | Home settings |
| "Where (a camera can choose otherwise)" | "Where to keep video" + hint "A camera can choose its own places in its settings." | form |
| "on the camera" / "at home (the agent)" / "on the server" | "On each camera" / "At home" / "On the server" (+ one-line hints) | form |
| "How long (days, 0 = until the disk is nearly full)" | per place "Keep for [ ] days", empty = "until space runs low" | form |
| "most on a camera (GB)" | "Use at most [ ] GB on each camera" | form |
| "saved" | "✓ Saved." | form |
| "tick at least one place" | "⚠ Pick at least one place." | form |
| "Pictures and the list of periods always go to the home and the server; this is about the video." | "Pictures and the list of what happened always go to the home and the server. This choice is only about the video." | form footer |
| "no picture yet" | "No picture yet" / "No picture today" / skeleton | card |
| "· offline" | "Offline · seen <ago>" | card |
| "No cameras yet: open this app…" | empty panel (Playbook §6) | home |
| "wrong password" | "That password didn't work. After 5 wrong tries, wait a few minutes before trying again." | owner log-in panel |

Fixed vocabulary for the whole app: SYSTEM §11.

## 3. Progressive disclosure

| Level | Always visible | One tap | Two taps |
|---|---|---|---|
| L1 | home name, status headline + sub line, camera cards with status | a camera's view | — |
| L2 | owner notice (when cameras wait) | status details: problems with what to do; Review → waiting card | — |
| L3 | picture age badge (when old) | — | More details (connection, home computer, server link, space, addresses, per-camera list) |
| L4 | "Owner log in" / "Log out" (quiet, top bar); Home settings row with the saved setting | Video kept form; owner log-in panel | Remove confirm |

## 4. Roles

| Part | Outside, logged out | Outside, owner | Home Wi-Fi, viewer | Home Wi-Fi, owner |
|---|---|---|---|---|
| Top bar right | — | "Owner" + "Log out" | "Owner log in" | "Owner" + "Log out" |
| Owner log-in panel | — (03-login instead) | — | on demand | — |
| Home name, status card, details | — | shown (+ "Space on the server") | shown | shown |
| Camera cards | — | shown | shown | shown |
| Waiting cards | — | with Approve / Remove | with "Waiting for the owner to approve." | with Approve / Remove |
| Waiting notice | — | shown when any wait | hidden | shown when any wait |
| Home settings (Video kept) | — | shown | hidden | shown |

Owner-only actions are refused by the home anyway; hiding them avoids offering what would fail.
Waiting cameras are the exception: everyone sees them, because the person who just set one up
needs to know it is waiting and for whom **[F-010]**.

## 5. Health problems: words and what to do

Each problem from Health shows three lines in the details: headline (also the status card
headline when it is the only one), detail, what to do. Values in `<…>` come from the problem.

| Problem (Health data) | Headline | Detail | What to do |
|---|---|---|---|
| home computer offline | "The home is offline" | "Last heard <ago> (<hh:mm>)." | "Check that the home computer is on and has internet. Cameras show again when it's back." |
| home disk full | "Space at home is full" | "The oldest video is being deleted to make room." | "Keep video at home for fewer days in Video kept, or free up space on the home computer." |
| home disk almost full | "Space at home is almost full" | "<x> GB free." | same as above |
| server disk full | "Space on the server is full" | "The oldest video is being deleted to make room." | "Keep video on the server for fewer days in Video kept." |
| server disk almost full | "Space on the server is almost full" | "<x> GB free." | same as above |
| home not linked to the server | "The home can't reach the server" | "Video waits at home and is sent when the link is back." | "Check the home's internet." |
| many pieces waiting to send | "<N> videos still to send to the server" | "The home sends them as fast as its internet allows." | "Nothing to do unless this number keeps growing; then check the home's internet." |
| camera offline | "<name> is offline" | "Last seen <ago>." (+ " Battery was <n>%." if known) | "Check that it's on, plugged in, and has the camera page or app open." |
| camera battery low | "<name>'s battery is low (<n>%)" | "It stops recording when the battery runs out." | "Plug it in." |
| camera hot | "<name> is hot" | "It records at lower quality to cool down." | "Move it out of the sun or away from heat." |

Short detail used in the status card sub line (row 5 of Playbook §3): camera offline "Seen
<ago>"; battery low "Plug it in"; hot "Recording at lower quality"; home disk "<x> GB free" or
"Deleting the oldest video"; link down "Video waits at home"; pieces "Sending"; server disk as
home disk.

**Error reasons** (for "Couldn't approve / remove / save: <reason>."): home offline → "the home is
offline"; not connected → "the connection was lost"; owner login needed → "your owner login has
ended; log in again"; anything else → the reply text as sent, lower-case first letter.

## 6. Naming and ordering rules

- Cameras: their owner-given name, never an id. Sorted: approved online, approved offline (and
  retired), then waiting; each group by name, case ignored.
- Homes: by name, case ignored.
- Places always in the order camera, home, server.
- Counts use numerals ("2 things to check", "1 camera online"); singular for 1.
