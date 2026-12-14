# Home overview: layout blueprint

Screen: `/watch` before a camera is opened. Follows [SYSTEM.md](../SYSTEM.md) (tokens in
`var(--…)`). Why each thing sits where it sits: [decisions.md](decisions.md). States and odd
cases: [EdgeCase_State_Playbook.md](EdgeCase_State_Playbook.md). Behaviour:
[Interaction_Flow_Spec.md](Interaction_Flow_Spec.md).

## 1. Zones, top to bottom (all widths)

| # | Zone | Who sees it | Level |
|---|---|---|---|
| A | Top bar: "homecam" left, owner control right | everyone | frame / L4 |
| B | Banner slot (connection problems only) | everyone, only when not connected | state |
| C | Owner log-in panel (opened from A) | home Wi-Fi viewer, only when opened | L4 |
| D | Page title: the home's name (h1) | everyone | L1 anchor |
| E | Status card (Health summary; opens to details) | everyone | L1 |
| F | Waiting notice ("Porch wants to join.") | owner, only when a camera waits | L2 |
| G | Camera grid: approved cameras (online first, then by name), then waiting cameras | everyone | L1 |
| H | Home settings: "Video kept" fold row | owner | L4 |

Removed from today's page: the "Watch" title, the connection line, the "Owner" fold above the
home, the "New cameras want to join" box, the "No cameras yet" line when cameras wait.

With several homes: D becomes one h1 "Your homes" at the top, then per home an h2 with the
home's name followed by E, F, G, H; `--sp-7` (48 px) between homes, and a 1 px `--border` line
above each home after the first.

## 2. Phone, 390 px (owner, one camera waiting, one problem)

```
y=0    ┌──────────────────────────────────────────┐
       │ homecam                  Owner  Log out  │ A  52 px, inner padding 16
y=52   ├──────────────────────────────────────────┤
       │                                          │   24 px
y=76   │ Test home                                │ D  h1 24/30 px
       │                                          │   12 px
y=118  │ ╭──────────────────────────────────────╮ │ E  status card, --surface, r 14
       │ │ ● Garage is offline         Details ▾│ │    headline --fs-lg 600, dot 10 px warn
       │ │   Seen 3 h ago · checked 1 min ago   │ │    sub --fs-sm muted
       │ ╰──────────────────────────────────────╯ │    ~76 px tall
       │                                          │   12 px
y=206  │ ▌Porch wants to join.          [Review]  │ F  notice, --warn-bg, 4 px left edge
       │ ▌Only approve a camera you just set up.  │    ~64 px; Review = secondary, 44 px
       │                                          │   16 px
y=286  │ ┌────────────────┐  ┌────────────────┐   │ G  2 columns, gap 12
       │ │   [picture]    │  │   [picture]    │   │    picture 173 × 97 (16:9)
       │ │                │  │ No picture yet │   │    age badge only if > 10 min old
       │ │ Desk           │  │ Garage         │   │    name --fs-md 600, 1 line
       │ │ ● Online       │  │ ● Offline · 3 h│   │    status --fs-sm, dot + words
       │ └────────────────┘  └────────────────┘   │    card ~164 px tall
       │ ┌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┐                       │    waiting card: dashed border
       │ ╎  ⊕ New camera  ╎                       │    placeholder --surface-2, 97 px
       │ ╎ Porch          ╎                       │
       │ ╎ (Waiting to join)                      │    badge warn
       │ ╎ Connected now  ╎                       │    --fs-sm muted
       │ ╎ [   Approve   ]╎                       │    primary, full card width, 44
       │ ╎ [   Remove    ]╎                       │    danger-secondary, full width, 44
       │ └╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┘                       │
       │                                          │   32 px
       │ Home settings                            │ H  h2 --fs-lg 600
       │ ╭──────────────────────────────────────╮ │    fold row, --surface, r 14, ≥ 64 px
       │ │ Video kept                 Details ▾ │ │    title --fs-md 600
       │ │ At home and on the server            │ │    line 1 --fs-sm --text
       │ │ Home: until space runs low ·         │ │    line 2 --fs-sm muted, wraps
       │ │ Server: 30 days                      │ │
       │ ╰──────────────────────────────────────╯ │
       │                                          │   48 px bottom padding
       └──────────────────────────────────────────┘
```

First camera card top: about 286 px with the notice, about 206 px without (today 395 px). With
four approved cameras and no notice, all four cards end at about 550 px, inside an 844 px
phone screen.

Family member on the home Wi-Fi (viewer) at the same width: A shows "Owner log in" on the
right; F and H are absent; the waiting card shows "Waiting for the owner to approve" instead of
the buttons.

## 3. Top bar (A), banner (B), owner panel (C), title (D)

**Top bar.** Height 52 px; inner row max `64rem`, padding `0 var(--sp-4)`, `display:flex;
justify-content: space-between; align-items: center`. Left: "homecam" link to `/`, `--fs-lg`
600, `--text`. Right, by role:

| Role | Right side |
|---|---|
| Outside, logged out | nothing (the login screen, 03-login, is the whole page) |
| Home Wi-Fi viewer | quiet button "Owner log in" |
| Owner (either place) | text "Owner" (`--fs-sm` muted) then, 8 px later, quiet button "Log out" |

**Banner.** In the slot under the top bar, full width, inner row `64rem`, padding
`var(--sp-3) var(--sp-4)`. Dot + line 1 (`--fs-md`) + optional line 2 (`--fs-sm`). Exact texts
and tones: Playbook §1. Hidden (no space kept) when connected.

**Owner log-in panel.** Inside `main`, above D, `--surface` panel, `max-width: 28rem`, margin
top `--sp-4`.

```
╭────────────────────────────────────────╮
│ Owner log in                           │  --fs-lg 600 (h2)
│ The owner can approve new cameras and  │  --fs-sm muted
│ choose where video is kept.            │
│                                        │  12 px
│ Owner password                         │  label --fs-md 600
│ [______________________________]       │  input type=password, full width, 44
│ ⚠ That password didn't work. After 5   │  error --fs-sm danger (only on error)
│   wrong tries, wait a few minutes      │
│   before trying again.                 │
│                                        │  12 px
│ [ Log in ]   Cancel                    │  primary + quiet, row, gap 8
╰────────────────────────────────────────╯
```

**Title.** h1 = the home's name, `--fs-xl` 600, wraps (never truncated). Margin `--sp-5` top,
`--sp-3` bottom. `document.title` = "<home name> · homecam" ("Your homes · homecam" with
several; "homecam" before the name is known).

## 4. Status card (E) and its details

Closed: a `<button aria-expanded="false">` filling the content width, `--surface`, radius
`--r-lg`, padding `--sp-4`, text left-aligned. Grid: `[dot 10px] [text 1fr] [Details ▾]`, gap
`--sp-3`, dot aligned to the headline's first line.

- Headline: `--fs-lg` 600, `--text` (the dot carries the tone; words are not colored except
  "The home is offline", which is `--danger`). Wraps up to 2 lines.
- Sub line: `--fs-sm` `--text-muted`, wraps. Always ends with "checked <ago>" once Health is
  known.
- Right: "Details ▾" closed, "Hide ▴" open, quiet style, `--fs-sm`.

Exact headline and sub line per state: Playbook §3 and IA §5.

Open: the details appear inside the same card, under a 1 px `--border` line, `--sp-4` padding,
`max-width: 40rem` for the text.

```
│ ● Garage is offline                  Hide ▴│
│   Seen 3 h ago · checked 1 min ago          │
│ ─────────────────────────────────────────── │
│ ● Garage is offline                         │  problem: dot + headline --fs-md 600
│   Last seen 3 h ago, battery was 100%.      │  detail --fs-sm --text
│   Check that it's on, plugged in, and has   │  what to do --fs-sm muted
│   the camera page or app open.              │
│                                             │  16 px between problems
│ More details ▾                              │  quiet fold, 44 px
│   Connection     Watching through the server│
│   Home computer  Running, started 3 days ago│
│   Server link    Linked, everything sent    │
│   Space at home  173.6 GB free of 929.5 GB  │
│                  Keeps 92.9 GB free. Video  │
│                  since Sun 13 Dec.          │
│   Space on the server  (server view only)   │
│   Open at home   http://192.168.1.194:3096 │  links, one per line, break anywhere
│                                             │
│   Cameras                                   │  h3 --fs-md 600
│   Desk    Online · battery 100%, charging   │
│           Moved 1 min ago · picture just now│
│   Garage  Offline · seen 3 h ago            │
│           (battery was 100%)                │
│           Moved 3 h ago · no picture yet    │
│   Porch   Waiting to join                   │
│                                             │
│   Checked 1 min ago.                        │  --fs-sm muted
```

- Problems: a list, each item = dot (warn, or danger for the home offline) + headline + detail +
  what to do. Texts: IA §5. With no problems, the list is replaced by "Nothing to check." in
  `--fs-sm` muted.
- More details: a `<dl>`. From 40rem: two columns, label column `9rem`. Under 40rem: label
  above value. Labels `--fs-sm` 600 muted; values `--fs-md` `--text`; rows separated by
  `--sp-2`. "Space on the server" only on the server's page.
- Camera rows: name (600) + status line + activity line, stacked; names wrap.
- When the home is offline (outside), More details starts with a line in `--fs-sm` 600:
  "From the home's last report, 14:02 (12 min ago)." and "Checked" uses that report time.

## 5. Waiting notice (F)

Owner only, when at least one camera waits. `--warn-bg` panel, 4 px left edge `--warn-dot`,
radius `--r-lg`, padding `--sp-3 --sp-4`. Row: text block (1fr) + "Review" secondary button.
Under 360 px the button drops under the text.

- Line 1 (`--fs-md` 600 `--text`): "Porch wants to join." / "2 new cameras want to join." (3+:
  same pattern).
- Line 2 (`--fs-sm` `--text`): "Only approve a camera you just set up."

## 6. Camera grid (G) and cards

Grid: phone `grid-template-columns: repeat(auto-fit, minmax(10.5rem, 1fr))`, gap `--sp-3`; from
40rem `repeat(auto-fill, minmax(16rem, 1fr))`, gap `--sp-4`. Order: approved online cameras by
name (case ignored), approved offline by name, then waiting cameras by name.

**Camera card** (`<button>`, SYSTEM §6):

| Part | Spec |
|---|---|
| Picture | 16:9, `object-fit: cover`, `alt=""`; bg `--surface-2` while loading or when absent |
| Age badge | on the picture, bottom-right, 6 px in; `--scrim` + white `--fs-sm`; only when the picture is older than 10 min: "<ago>" ("25 min ago", "3 h ago"; older than 24 h never shows, see empty) |
| Empty picture | centered `--fs-sm` muted text on `--surface-2`: "No picture yet" (camera never sent one) or "No picture today" (none in the last 24 h) |
| Name | `--fs-md` 600, one line, ellipsis, `title` = full name; padding `--sp-3 --sp-3 0` |
| Status | `--fs-sm`, dot 8 px + words, padding `--sp-1 --sp-3 --sp-3`: online = ok dot + "Online" in `--ok`; offline = off dot + "Offline · seen 3 h ago" in muted (or "Offline" if never seen); unknown = ring + "Not known right now" |
| Accessible name | "<name>, online" / "<name>, offline, seen 3 h ago" / "<name>, status not known" |

**Waiting card** (a `<div>`, not a button; it opens nothing):

| Part | Spec |
|---|---|
| Frame | as a card, but border 1 px dashed `--border-strong`, bg `--card` |
| Placeholder | 16:9 `--surface-2`, centered inline SVG camera outline (24 px, `--text-muted`) above "New camera" `--fs-sm` muted |
| Name | as on a camera card |
| Badge | "Waiting to join", warn badge, under the name |
| Seen | `--fs-sm` muted: "Connected now" / "Last seen 5 min ago" |
| Actions (owner) | "Approve" primary, then "Remove" danger-secondary; each full card width, stacked, gap `--sp-2`, padding `--sp-3` |
| Note (viewer) | `--fs-sm` muted: "Waiting for the owner to approve." |
| Confirm (after Remove) | the actions area is replaced by: "Remove Porch? It can ask to join again." (`--fs-sm`) then "Remove" danger + "Cancel" quiet, stacked full width |
| Error | `--fs-sm` `--danger` "⚠ …" above the buttons |

## 7. Home settings (H)

Owner only. h2 "Home settings" (`--fs-lg` 600), `--sp-6` above, `--sp-3` below. One fold row,
"Video kept":

- Closed: a `<button aria-expanded>` like the status card (no dot): title "Video kept"
  (`--fs-md` 600) + optional warn badge "Not saved" right after the title; line 1 places,
  line 2 limits (texts: Interaction §6); "Details ▾" right.
- Open: the form inside the same panel, under a 1 px `--border` line, `max-width: 40rem`:

```
Where to keep video                         legend --fs-md 600
A camera can choose its own places in its   hint --fs-sm muted
settings.
[✓] On each camera                          checkbox row ≥ 44 px
    In the camera's own storage.            hint --fs-sm muted, indented 28 px
    Keep for [      ] days                  indented 28 px; field 6rem; only when ticked
    Use at most [ 8 ] GB on each camera     only when ticked
[✓] At home
    On the home computer.
    Keep for [      ] days
[ ] On the server                           only if the home has a server
    A copy outside the home, safe if the
    home computer breaks.
⚠ Pick at least one place.                  error, under the group (only on error)

Leave days empty to keep video until space  hint --fs-sm muted
runs low; then the oldest goes first.

⚠ Saving deletes video older than 7 days    warn: --warn-bg strip, --fs-sm, only when a
  at home.                                  limit gets stricter
[ Save ]  Cancel   ✓ Saved.                 primary + quiet (only when changed) + done note

Pictures and the list of what happened      footer --fs-sm muted
always go to the home and the server. This
choice is only about the video.
```

Day fields: `inputmode="numeric"`, placeholder "no limit", label "Keep for" with unit "days"
after. GB field: label "Use at most", unit "GB on each camera", default 8.

## 8. Desktop, 1280 px

Same single column; `main` is `64rem` (1024 px) wide, starting at x = 128.

```
┌────────────────────────────────────────────────────────────────────────────────────────┐
│ homecam                                                              Owner   Log out   │
├────────────────────────────────────────────────────────────────────────────────────────┤
│        Test home                                                                       │
│        ╭──────────────────────────────────────────────────────────────────────────╮    │
│        │ ● Garage is offline                                          Details ▾   │    │
│        │   Seen 3 h ago · checked 1 min ago                                       │    │
│        ╰──────────────────────────────────────────────────────────────────────────╯    │
│        ▌Porch wants to join.  Only approve a camera you just set up.     [Review]      │
│        ┌──────────────────────┐ ┌──────────────────────┐ ┌──────────────────────┐      │
│        │                      │ │                      │ │  ⊕ New camera        │      │
│        │  picture 330 × 186   │ │  No picture today    │ │                      │      │
│        │                      │ │                      │ │                      │      │
│        │ Desk                 │ │ Garage               │ │ Porch                │      │
│        │ ● Online             │ │ ● Offline · 3 h ago  │ │ (Waiting to join)    │      │
│        └──────────────────────┘ └──────────────────────┘ │ Connected now        │      │
│                                                          │ [Approve]            │      │
│                                                          │ [Remove ]            │      │
│                                                          └──────────────────────┘      │
│        Home settings                                                                   │
│        ╭──────────────────────────────────────────────────────────────────────────╮    │
│        │ Video kept                                                   Details ▾   │    │
│        │ At home and on the server                                                │    │
│        │ Home: until space runs low · Server: 30 days                             │    │
│        ╰──────────────────────────────────────────────────────────────────────────╯    │
└────────────────────────────────────────────────────────────────────────────────────────┘
```

- Notice: one line from 40rem (line 1 and line 2 side by side, separated by a space).
- In wide waiting cards, Approve and Remove sit side by side (`flex-wrap: wrap`, each `flex: 1
  1 8rem`), stacked when narrow.
- Buttons and fields 36 px tall with a fine pointer, 44 px on touch (SYSTEM §3).

## 9. Dark mode

Same layout; tokens switch (SYSTEM §1). Pictures are not dimmed. The picture placeholder uses
`--surface-2` (not black), so "No picture yet" reads as an empty state, not a dead camera.
