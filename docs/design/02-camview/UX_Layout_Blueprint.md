# Camera view: layout blueprint

Screen: `/watch#camera=<id>`, opened by tapping a camera card on the Home overview, and its
settings screen `/watch#camera=<id>&settings` (owner). Follows [SYSTEM.md](../SYSTEM.md) (tokens in
`var(--…)`; new shared parts in SYSTEM §12-§16). Why each thing sits where it sits:
[decisions.md](decisions.md). Behaviour: [Interaction_Flow_Spec.md](Interaction_Flow_Spec.md).
States: [EdgeCase_State_Playbook.md](EdgeCase_State_Playbook.md). Words:
[Information_Architecture_Taxonomy.md](Information_Architecture_Taxonomy.md).

## 1. Zones, top to bottom

| # | Zone | Who sees it | Level |
|---|---|---|---|
| A | Top bar (shared frame, unchanged) | everyone | frame |
| B | Banner slot (shared frame: connection problems only) | everyone, when not connected | state |
| C | Owner log-in panel (shared frame, opened from A) | home Wi-Fi viewer, when opened | L4 |
| D | Header: "‹ Cameras", "Settings" (owner), h1 name, camera status | everyone (Settings: owner) | L1 anchor / L4 |
| E | Home notice ("The home is offline.") | owner outside, only when the home is offline | state |
| F | Stage: 16:9 player with badge and messages on the picture | everyone | L1 |
| G | Now bar: what the stage shows + "Watch live" / "Stop live" | everyone | L1 / L2 |
| H | Day bar: ‹ · day ▾ · › · Today | everyone | L2 |
| I | Hour bar: caption + 24 hour columns + labels | everyone | L2 |
| J | List: Day summary row, then hour groups of video rows; the playing row has a drawer | everyone (Delete: owner) | L1 / L2 / L4 |

Removed from today's page: the grey status line under the player, the bar "Live ‹ day date day ›",
the always-open recap block with its looping video, Save and Delete under every tile, the "Camera
settings" fold after the list (moved to its own screen, §9).

## 2. Phone, 390 px (owner, Desk online, today, live, scrolled to top)

```
y=0    ┌──────────────────────────────────────────┐
       │ homecam                  Owner  Log out  │ A  52 px (shared)
y=52   ├──────────────────────────────────────────┤
       │                                          │   12 px
y=64   │ ‹ Cameras                  ⚙ Settings    │ D  row 1: two quiet buttons, 44 px
y=108  │                                          │   4 px
y=112  │ Desk                          ● Online   │    h1 --fs-xl 600 left; status --fs-sm right
y=142  │                                          │   12 px
y=154  │ ┌──────────────────────────────────────┐ │ F  stage 358 × 201, #000, r --r-md
       │ │[● Live]                              │ │    badge top-left, 8 px in
       │ │                                      │ │
       │ │            live video                │ │
       │ │                                   [⛶]│ │    full screen, bottom-right, 44 × 44
y=355  │ └──────────────────────────────────────┘ │
       │ ● Live now                [ Stop live ]  │ G  now bar, 52 px (44 button + 4 px top/bottom)
y=407  │                                          │   12 px
y=419  │ [‹]   [    Today ▾    ]  [›]             │ H  44 px; label min-width 10rem; › disabled
y=463  │                                          │   8 px
y=471  │ 31 videos                                │ I  caption --fs-sm muted, 20 px
y=491  │ ▁ ▁   ▂ ▅ █ ▃ ▂ ▁ ▃ ▆ ▄ ▂ ▁ ▁ ▃ ▂ │      │    bars 44 px tall area, 24 columns, gap 2
y=535  │ 00          06          12          18   │    labels --fs-sm muted, 18 px
y=553  │                                          │   16 px
y=569  │ 22:00                          4 videos  │ J  hour heading, 32 px, sticky
y=601  │ ┌────────────┐ 22:52                      │    row 80 px: picture 112 × 63, gap 12
       │ │  picture   │ 7 s of movement            │    time --fs-md 600; line 2 --fs-sm muted
       │ │  + boxes   │                            │
       │ └────────────┘                            │
y=681  │ ┌────────────┐ 22:41                      │
       │ │            │ 9 s of movement            │
       │ │            │ (Close to the camera)      │    neutral badge, line 3
       │ └────────────┘                            │
       ⋮                                          ⋮
```

The first video row starts at about 601 px (today about 900 px with the recap open, and the first
row is under the recap). On a finished day the Day summary row (80 px + 12 px gap) comes first.

**Scrolled:** the stage and the now bar stay at the top (sticky block, 253 px on an 844 px phone,
§10); the hour heading of the group in view sticks under them; the rows scroll beneath. Header,
day bar and hour bar scroll away.

**Playing a past video** (row tapped): the badge reads "Today 22:41"; the now bar reads
"Today, 22:41 · 24 s video" with "Watch live" (primary) at its right; the row turns selected and
opens its drawer (§7):

```
       │┃┌────────────┐ 22:41 · Playing           │ selected: --surface bg, 4 px --accent left edge
       │┃│            │ 9 s of movement           │
       │┃└────────────┘ (Close to the camera)     │
       │┃[ Save video ] [ Share ] [ Delete ]      │ drawer: 44 px buttons, gap 8, wraps
       │┃Getting the video ready: 40%             │ row message line (only when there is one)
```

Viewer on the home Wi-Fi at the same width: no "⚙ Settings", no "Delete"; the top bar shows
"Owner log in".

## 3. Header (D)

- Row 1 (`display:flex; justify-content: space-between`): left, quiet button "‹ Cameras" (glyph
  U+2039, `--tap` tall, padding `0 var(--sp-2)`, its left text edge at the content edge); right
  (owner only), quiet button with an inline 20 px gear SVG (`aria-hidden`, `currentColor`) then
  "Settings"; when the settings form has unsaved edits, a warn badge "Not saved" follows the word
  (inside the button).
- Row 2: grid `[h1 1fr] [status auto]`, gap `--sp-3`, aligned to the h1's first line.
  - h1: the camera name, `--fs-xl` 600, wraps, never truncated. `tabindex="-1"` (focus target).
  - Status: dot 8 px + words, `--fs-sm`, `white-space: nowrap`: as the card (SYSTEM §7):
    "● Online" (`--ok`), "● Offline · seen 1 h ago" (`--text-muted`), "● Retired"
    (`--text-muted`, off dot), "○ Not known right now" (ring). Under 22rem of free width the status
    drops under the h1 (`flex-wrap`).
- Desktop (≥ 60rem): one row: "‹ Cameras", h1 (`--fs-xl`), status, then "⚙ Settings" pushed right
  (`margin-left: auto`). Gap `--sp-3`.
- Spacing: `--sp-3` above row 1, `--sp-1` between rows, `--sp-3` under the header.

**Home notice (E)**, owner outside, home offline: under the header, a notice panel (SYSTEM §6,
4 px left edge `--danger`, bg `--danger-bg`), `--sp-3` under it. Line 1 (`--fs-md` 600): "The home
is offline." Line 2 (`--fs-sm`): "Videos kept on the server still play. Live video and changes wait
until it's back."

## 4. Stage (F) and now bar (G)

**Stage** (SYSTEM §12): a `div` 16:9 (`aspect-ratio: 16/9`), width 100% of its column, bg `#000`
in both modes, radius `--r-md`, overflow hidden, `position: relative`. Inside:

| Layer | Spec |
|---|---|
| Video | `<video playsinline muted>` filling the box, `object-fit: contain`. `controls` only for past videos and the summary video. |
| Picture | when no video plays: the camera's latest picture (or, while a past video loads, that period's picture), `object-fit: contain`, under a 50% black layer when a message shows |
| Badge | top-left, 8 px in, SYSTEM picture badge (`--scrim`, white, `--fs-sm` 600, radius `--r-sm`, padding `2px var(--sp-2)`): live "● Live" (dot 8 px `--live` with a 1.5 px white border); past "Today 22:41" / "Sat 12 Dec 15:02"; summary "Day summary". No badge in message states. |
| Message | centred, `max-width: min(20rem, 90%)`, bg `--scrim`, radius `--r-md`, padding `--sp-3 --sp-4`, white text, centred: title `--fs-md` 600, optional line `--fs-sm`, optional on-picture button(s) under it with `--sp-2` gap (SYSTEM §12). Texts: Playbook §1. |
| Full screen | live only: bottom-right, 8 px in, 44 × 44, `--scrim` bg, radius `--r-sm`, white 20 px corners SVG, `aria-label="Full screen"` |
| End buttons | when a past video ends: centred, on-picture buttons "‹ Earlier video" and "Later video ›", side by side (stacked under 22rem of stage width) |

**Now bar**: directly under the stage, `min-height: 52px`, `display:flex; align-items:center;
justify-content: space-between; gap: var(--sp-3)`, padding `var(--sp-1) 0`, bg `--bg`.

- Left: one line, `--fs-md`, wraps to 2 lines at most, then ellipsis. Texts per state:
  Interaction §2 and Playbook §1. "Live now" is `--text` 600 with an 8 px `--live` dot before it;
  past-video text is `--text` 600 for the time part ("Today, 22:41") and 400 for " · 24 s video";
  idle and connecting texts are `--text-muted` 400.
- Right: the live toggle: "Watch live" (primary) or "Stop live" (secondary); `--tap` tall; never
  moves (it is the last item, `flex: none`).
- While a past video or the summary is on the stage and live can't start, a second line under the
  text, `--fs-sm` muted, says why ("Garage is offline", "Not connected", "The home is offline"); the
  disabled toggle's `aria-describedby` points to it (critique 1, C2-08).

## 5. Day bar (H) and hour bar (I)

**Day bar**: flex row, gap `--sp-2`, `--tap` tall:

1. "‹" secondary button, square (`width: var(--tap)`), `aria-label="Previous day"`.
2. Day label: secondary button, `min-width: 10rem`, text centred, `--fs-md` 600, tabular numbers:
   "Today ▾", "Yesterday ▾", "Sat 12 Dec ▾", "Fri 12 Dec 2025 ▾" (year only when not the current
   year). "▾" is `aria-hidden`. A visually hidden `<input type="date">` sits next to it (max = today
   in home time).
3. "›" secondary, square, `aria-label="Next day"`; disabled on today.
4. Only when not on today: quiet button "Today".

**Hour bar**: `--sp-2` under the day bar.

- Caption row, 20 px, `--fs-sm` `--text-muted`: left "31 videos" ("1 video", "No videos",
  "Loading…" in the skeleton, after 1 s); right, only when the browser's time offset differs from the
  home's on the shown day: "Times are home time."
- Bars area: height 44 px, `display:grid; grid-template-columns: repeat(24, 1fr); gap: 2px;
  align-items: end`. Per hour:
  - with videos: a `<button>` filling the column's full 44 px height (the hit area), drawing a bar at
    its bottom: height `6px + 32px × count / max` (max = the day's busiest hour), bg `--accent`,
    radius `2px 2px 0 0`;
  - no videos, hour already passed: a 2 px `--border-strong` baseline tick at the bottom;
  - hour not yet come (today only): nothing (the bar visibly ends at now);
  - "now" (today only): a 1 px `--text-muted` vertical line at the current minute's x position,
    full height;
  - in view: the hour whose group heading is at the top of the list gets a 3 px `--text` underline
    under its column (inside the 44 px, under the bar).
- Labels row, 18 px: "00", "06", "12", "18" under columns 0, 6, 12, 18, left-aligned to their
  column, `--fs-sm` `--text-muted`, tabular numbers.

## 6. List (J): groups and headings

- A visually hidden h2 "Videos on <day label>" starts the list (screen reader landmark).
- On a finished day with a summary: the Day summary row (§7) first, then `--sp-3`.
- Hour group: heading `<h3>` 32 px tall, flex space-between: left the hour "22:00" (`--fs-sm` 600
  `--text`, tabular), right "4 videos" (`--fs-sm` `--text-muted`); bg `--bg`; 1 px `--border`
  bottom. `position: sticky; top: var(--stick-top)` (Interaction §7). `scroll-margin-top` equals
  the same value so jumps land under the sticky parts.
- Rows in a group: `--sp-1` gap; group gap `--sp-4`.
- More than 20 videos in an hour: the 20 newest, then a quiet button, full width, `--tap` tall,
  "Show 14 more from 15:00".
- After the last group: `--sp-7` bottom padding.
- Empty, loading and error panels replace the groups: Playbook §2.

## 7. Rows

**Video row** (`<li>` holding a `<button class="row">` and, when selected, the drawer):

| Part | Spec |
|---|---|
| Button | full width, grid `[picture] [text 1fr]`, gap `--sp-3`, padding `--sp-2`, radius `--r-md`, no border, bg transparent; hover (fine pointer) bg `--surface`; min-height 80 px (phone) / 88 px (desktop) |
| Picture | 112 × 63 phone, 128 × 72 from 60rem; radius `--r-sm`; `object-fit: cover`; bg `--surface-2`; `alt=""` |
| Boxes | the period's movement boxes drawn over the picture, scaled from the record's picture size: 2 px solid white with a 1 px `rgba(0,0,0,.6)` line outside it (`outline`), no fill. Not drawn on the summary row. |
| No picture | centred `--fs-sm` `--text-muted` on `--surface-2`: "No picture" (none stored or failed). Loading: skeleton pulse, no text. |
| Line 1 | time "22:41" `--fs-md` 600 tabular; when selected followed by " · Playing" in `--accent` 600 |
| Line 2 | `--fs-sm` `--text-muted`: "9 s of movement" / "Cut short" ; or an ok badge "Recording now" |
| Line 3 | optional neutral badge "Close to the camera" (SYSTEM §7, neutral) |
| Row message | optional, under the text, `--fs-sm`: progress (`--text-muted`), done (`--ok`, "✓ …"), error (`--danger`, "⚠ …"). Shown on its row even when the row is not selected. |
| Accessible name | "22:41, 9 seconds of movement, close to the camera" (+ ", playing" when selected; ", recording now"; ", cut short") |

**Selected row** (the one on the stage): `aria-current="true"`, bg `--surface`, a 4 px `--accent`
left edge (inset box), radius `--r-md` around button and drawer together.

**Drawer** (only on the selected row): under the button, inside the same rounded area, padding
`0 var(--sp-2) var(--sp-2)`; a flex row, gap `--sp-2`, `flex-wrap: wrap`; buttons `--tap` tall,
secondary, "Delete" danger-secondary and last. Under 22rem of row width each button takes
`flex: 1 1 auto`. Contents per kind:

| Row kind | Drawer |
|---|---|
| Finished video | "Save video" · "Share" (only if the browser can share the file) · "Delete" (owner) |
| Still recording | text `--fs-sm` muted "You can save it when it's done recording." · "Delete" (owner) |
| Cut short | text "This video was cut short when <camera> stopped recording, so it can't be saved." · "Delete" (owner) |
| Day summary | "Save video" (if the video exists) · "Save picture" · "Share" (if possible) · quiet "Open picture" |
| Delete confirm | replaces the buttons: text `--fs-md` "Delete this video everywhere? It can't be undone." (`min-height: var(--tap)`) then "Delete" (danger) + "Cancel" (quiet), gap `--sp-2`. A still-recording or cut-short drawer keeps its explaining line above the question. So the danger button always starts at least a tap and a gap below where the first "Delete" began (critique 1, C2-01) |

**Day summary row**: same grid as a video row, but with a 1 px `--border` outline (radius
`--r-md`). Picture = the summary picture (`object-fit: cover`). Line 1 "Day summary" (`--fs-md`
600). Line 2 `--fs-sm` muted: "10 s video of the day" or, without the video, "Picture of the day".
Accessible name "Day summary, 10 second video".

## 8. Desktop, 1280 px

`main` 64rem (1024 px), x = 128. Header one row. Below it a grid
`grid-template-columns: minmax(0, 1fr) 24rem; gap: var(--sp-5)` (left 616 px, right 384 px).

```
┌────────────────────────────────────────────────────────────────────────────────────────┐
│ homecam                                                              Owner   Log out   │
├────────────────────────────────────────────────────────────────────────────────────────┤
│        ‹ Cameras   Desk   ● Online                                     ⚙ Settings      │
│        ┌─────────────────────────────────────────┐  [‹] [  Sat 12 Dec ▾ ] [›]  Today   │
│        │[Sat 12 Dec 15:02]                       │  38 videos                          │
│        │                                         │  ▁ ▂ ▃ █ ▅ ▂ ▁   ▁ ▂ ▄ ▃ ▂ ▁ ...    │
│        │       stage 616 × 347                   │  00    06    12    18               │
│        │                                         │  ┌───────────────────────────────┐  │
│        │                                         │  │[summary pic] Day summary      │  │
│        │ ▶ ━━━━━━━━━━━━━━━━━━━━━━ 0:08 / 0:24   │  │              10 s video of... │  │
│        └─────────────────────────────────────────┘  └───────────────────────────────┘  │
│        Sat 12 Dec, 15:02 · 24 s video   [Watch live]  15:00                  4 videos  │
│                                                     ┃[pic 128×72] 15:02 · Playing     │
│        (left column sticky, top: --sp-4)            ┃             9 s of movement     │
│                                                     ┃[Save video] [Delete]            │
│                                                      [pic] 15:31                       │
│                                                            7 s of movement             │
│                                                      14:00                   6 videos  │
│                                                      ...                               │
└────────────────────────────────────────────────────────────────────────────────────────┘
```

- Left column: stage + now bar, `position: sticky; top: var(--sp-4)`; `align-self: start`.
- Right column: day bar + hour bar form a "list head", `position: sticky; top: 0`, bg `--bg`,
  padding-bottom `--sp-3`, 1 px `--border` bottom when stuck (always on is fine). Hour headings
  stick under it (`--stick-top` = list head height).
- Hour bar at 384 px: 16 px per hour.
- Buttons 36 px with a fine pointer, 44 px on touch (SYSTEM §3); rows keep 88 px.
- Between 40rem and 60rem: the phone layout (one column), with the stage capped as in §10.

## 9. Settings screen (owner): `#camera=<id>&settings`

Replaces the camera view in `main` (the view stays mounted, hidden, like the overview behind it).

```
       │ ‹ Desk                                   │ quiet back button, 44 px
       │ Desk settings                            │ h1 --fs-xl 600 (+ "Not saved" warn badge)
       │                                          │
       │ ╭──────────────────────────────────────╮ │ panel --surface r --r-lg p --sp-4,
       │ │ Name                                 │ │ max-width 40rem; label --fs-md 600
       │ │ [Desk______________________]         │ │ input full width (max 24rem)
       │ │                                      │ │ 16 px between groups
       │ │ Video                                │ │ fieldset legend --fs-md 600
       │ │ Quality       [ High (1080p)   ▾]    │ │ select; label above on phone
       │ │ Frames per second  [ 15 ]            │ │ field 6rem
       │ │ 1 to 30. Fewer frames use less space.│ │ hint --fs-sm muted
       │ │ Keep before movement [ 10 ] seconds  │ │ field 6rem + unit
       │ │ Keep after movement  [  5 ] seconds  │ │
       │ │ Up to 30 seconds each.               │ │ hint (shared by both)
       │ │                                      │ │
       │ │ Between videos                       │ │ legend
       │ │ (•) A picture every [ 60 ] seconds   │ │ radio rows ≥ 44 px; field inline
       │ │ ( ) Nothing                          │ │
       │ │                                      │ │
       │ │ Where to keep its video              │ │ legend
       │ │ (•) Same as the home                 │ │
       │ │     Now: at home and on the server.  │ │ hint, indented 28 px
       │ │ ( ) Choose for this camera           │ │
       │ │     [✓] On this camera               │ │ checkbox rows, indented 28 px,
       │ │     [ ] At home                      │ │ shown only when "Choose" is picked
       │ │     [ ] On the server                │ │ (server only if the home has one)
       │ │                                      │ │
       │ │ [ ] Retired                          │ │ checkbox row
       │ │     It stays here with its videos    │ │ hint --fs-sm muted, indented 28 px
       │ │     and isn't counted as offline.    │ │
       │ │     For a camera you've put away.    │ │
       │ │                                      │ │
       │ │ [ Save ]  Cancel   ✓ Saved.          │ │ primary + quiet (only when changed) + done
       │ ╰──────────────────────────────────────╯ │
       │                                          │ 32 px
       │ Remove this camera                       │ h2 --fs-lg 600
       │ ╭──────────────────────────────────────╮ │ panel --surface
       │ │ It stops recording here, and its     │ │ --fs-sm --text
       │ │ videos can't be opened from here any │ │
       │ │ more. To keep them in view, mark it  │ │
       │ │ Retired instead.                     │ │
       │ │ [ Remove camera ]                    │ │ danger-secondary
       │ ╰──────────────────────────────────────╯ │
```

- Field rules from SYSTEM §5 (labels above, hints and errors tied, 16 px text). From 40rem, the
  number fields sit label-left in one line ("Frames per second [15]"); under 40rem label above.
- "Low-quality video" appears as a third "Between videos" choice only when the camera already
  uses it (checked), with hint "Set up outside this page. Pick another choice to replace it."
- Quality gets a fourth option "<n>p (current)" only when the stored value isn't 480, 720 or 1080.
- The Remove confirm replaces the button inside its panel: text `--fs-md` "Remove Desk? Its videos
  can't be opened from here after this. To come back, it has to be approved again." then "Remove"
  (danger) + "Cancel" (quiet), stacked full width under 22rem, side by side otherwise.
- The offline line (Playbook §5) sits above the Save row, `--fs-sm` `--text-muted`.

## 10. Sticky parts and breakpoints

| Width / height | Stage | Sticky | `--stick-top` for hour headings |
|---|---|---|---|
| < 60rem wide, ≥ 30rem tall (phones upright, tablets) | 16:9 box, `width: min(100%, calc(28vh * 16 / 9))`, centred (`margin-inline: auto`), so it is never taller than 28% of the screen; the now bar under it keeps the full content width | stage + now bar as one block, `position: sticky; top: 0; z-index: 2`, bg `--bg`, padding-top `--sp-2` when stuck | height of that block (set by the page from a `ResizeObserver`) |
| < 30rem tall (phone on its side) | 16:9 box, `width: min(100%, calc((100svh - 104px) * 16 / 9))`, centred, so the stage and the now bar fit under the top bar (critique 1, C2-05) | nothing sticky except hour headings | 0 |
| ≥ 60rem wide | left column | left column (top `--sp-4`), right list head (top 0) | list head height |

Measured on an 844 px phone: block = 201 (video) + 52 (now bar) = 253 px, 30% of the screen; on a
667 px phone the video caps at 187 px and the block is 239 px (36%).

## 11. Dark mode

Tokens switch (SYSTEM §1). The stage stays `#000`; badges and messages keep `--scrim` and white
text in both modes; `--live` is the same red in both. Hour bars use `--accent` (light blue in dark).
Selected row: `--surface` bg with the `--accent` edge. Pictures are not dimmed except under a
message.
