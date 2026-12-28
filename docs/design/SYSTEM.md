# homecam visual system

Every screen follows it. If a screen needs something new, add it here and keep it short. All
values are CSS variables on `:root` in `web/styles/01-tokens.css`, with dark values in
`@media (prefers-color-scheme: dark)`. No web fonts, no icon fonts, no libraries: system fonts,
Unicode, small inline SVG.

## 1. Color tokens

| Token | Light | Dark | Use |
|---|---|---|---|
| `--bg` | `#ffffff` | `#121418` | page |
| `--surface` | `#f5f6f8` | `#1b1e24` | panels, notices, empty states |
| `--surface-2` | `#e9ecf0` | `#272b33` | picture placeholder, skeletons |
| `--card` | `#ffffff` | `#1b1e24` | camera cards |
| `--text` | `#1b1f24` | `#e7e9ec` | body text, names |
| `--text-muted` | `#58616c` | `#a2aab4` | hints, times, secondary lines |
| `--border` | `#d6dbe1` | `#323842` | card and panel edges (decorative) |
| `--border-strong` | `#7d8794` | `#78828f` | inputs, checkboxes, secondary buttons |
| `--accent` | `#1d5fb4` | `#7cb0ff` | links, quiet buttons, primary fill |
| `--on-accent` | `#ffffff` | `#0b1526` | text on `--accent` fill |
| `--ok` / `--ok-dot` / `--ok-bg` | `#1b7a3d` / `#2c9a52` / `#e7f5ec` | `#5ccf86` / `#4cc27a` / `#15291d` | good state |
| `--warn` / `--warn-dot` / `--warn-bg` | `#8f5200` / `#d08200` / `#fff3dc` | `#f2b452` / `#e9a43a` / `#2e2312` | needs a look, waiting |
| `--danger` / `--danger-bg` | `#b3261e` / `#fdecea` | `#ff8b82` / `#33191a` | errors, offline home or camera, delete |
| `--on-danger` | `#ffffff` | `#0b1526` | text on `--danger` fill |
| `--off` | `#7d8794` | `#8a939f` | retired / unknown dot |
| `--focus` | `#1d5fb4` | `#7cb0ff` | focus ring |
| `--scrim` | `rgba(0,0,0,.65)` | same | badge on a picture (white text) |
| `--live` | `#e5332a` | same | the dot of "● Live", on the scrim or next to text |

Contrast, computed (WCAG): text on bg 16.6 / 15.2; muted on bg 6.3 / 7.9, on surface 5.8 / 7.1,
on surface-2 5.3 / 6.1; accent on bg 6.3 / 8.4; on-accent on accent 6.3 / 8.3; ok on ok-bg
4.8 / 7.9; warn on warn-bg 5.7 / 8.4; danger on danger-bg 5.7 / 7.2; on-danger on danger
6.5 / 8.1. Non-text (need 3:1): border-strong 3.6 / 4.7; ok-dot 3.6 / 8.2; warn-dot 3.05 / 8.6;
off 3.6 / 5.9; focus 6.3 / 8.4. White on the scrim over a white picture: about 7:1.
`--border` is decorative only; anything a person must see to use (inputs, checkboxes) uses
`--border-strong`. Set `color-scheme: light dark` and `accent-color: var(--accent)`.

## 2. Type

System stack: `system-ui, -apple-system, "Segoe UI", Roboto, sans-serif`. Body line height 1.45,
headings 1.25. Weights 400 and 600 only. Use `font-variant-numeric: tabular-nums` for times and
sizes.

| Token | Size | Use |
|---|---|---|
| `--fs-sm` | `0.875rem` (14 px) | hints, meta, badges, times. Smallest size allowed. |
| `--fs-md` | `1rem` (16 px) | body, buttons, inputs (16 px stops phone zoom on focus) |
| `--fs-lg` | `1.125rem` (18 px) | status headline, section titles (h2) |
| `--fs-xl` | `1.5rem` (24 px) | page title (h1) |

## 3. Space, size, shape

- Spacing (4 px steps): `--sp-1 4px`, `--sp-2 8px`, `--sp-3 12px`, `--sp-4 16px`, `--sp-5 24px`,
  `--sp-6 32px`, `--sp-7 48px`.
- Page: `main` max width `64rem`, centered, side padding `--sp-4` (16 px) at every width; top bar
  inner row uses the same width and padding so its edges line up with the content.
- Radii: `--r-sm 6px` (buttons, inputs, picture badges), `--r-md 10px`
  (cards), `--r-lg 14px` (panels, empty states), `--r-full 999px` (dots, badges).
- Touch: `--tap 44px` on `(pointer: coarse)`, `36px` otherwise. Every button, link-button, fold
  summary and checkbox row is at least `--tap` tall and wide. Gap between adjacent targets at
  least `--sp-2`.
- No shadows. Separation comes from `--border` and `--surface`.
- Motion: only the skeleton pulse, fold open and the smooth scroll of an hour-bar jump; all off
  under `prefers-reduced-motion`.

## 4. Buttons

All: `min-height: var(--tap)`, padding `0 var(--sp-4)`, radius `--r-sm`, `--fs-md`, weight 600,
one line, no wrap (a button grows; inside a narrow card it takes the full width). Label says the
action as a verb ("Approve", "Save", "Log in"). Busy: label becomes the "-ing…" form ("Saving…"),
`aria-busy="true"`, `disabled`; the size does not change.

| Kind | Look | Use |
|---|---|---|
| Primary | fill `--accent`, text `--on-accent`, no border | the one main action of a block (at most one per card/panel) |
| Secondary | fill transparent, 1 px `--border-strong`, text `--text` | other actions next to a primary |
| Quiet | no fill, no border, text `--accent`, underline on hover | low-weight actions: "Details", "Cancel", "Log out", "Owner log in" |
| Danger | fill `--danger`, text `--on-danger` | the confirm step of something that can't be undone |
| Danger-secondary | transparent, 1 px `--danger`, text `--danger` | the first step of a removal ("Remove") |

Hover (fine pointer): primary/danger darken by `filter: brightness(.92)` (light) /
`brightness(1.1)` (dark); secondary gets `--surface`. Disabled: `opacity: .45`, `cursor:
not-allowed`, and a visible text nearby says why (never disabled without a reason on screen).

## 5. Form fields

- Label always visible, above the field, `--fs-md` 600 (or beside it for a checkbox). No
  placeholder-only fields. Placeholders may show a default ("no limit").
- Input: height `--tap` (at least 44 px on touch), padding `0 var(--sp-3)`, 1 px
  `--border-strong`, radius `--r-sm`, bg `--bg`, text `--text`, `--fs-md`.
- Hint: under the field, `--fs-sm` `--text-muted`, tied with `aria-describedby`.
- Error: under the field, `--fs-sm` `--danger`, starts with "⚠ " (U+26A0), tied with
  `aria-describedby`; the field border becomes 2 px `--danger`; `aria-invalid="true"`. Errors show
  on submit, not while typing.
- Checkbox / radio: native, 20 px, `accent-color`. The whole row (box plus label) is the
  `<label>`, at least `--tap` tall.
- Group: `<fieldset>` with a `<legend>` in `--fs-md` 600.
- Number with a unit: the unit sits after the field as text ("days", "GB"), field width `6rem`.

## 6. Cards and panels

- Camera card: `--card`, 1 px `--border`, radius `--r-md`, overflow hidden. Picture 16:9 on top,
  text below with padding `--sp-3`. Whole card is one `<button>` when it opens something. Hover:
  border `--border-strong`.
- Panel (notifications, notices, forms, empty states): `--surface`, radius `--r-lg`, padding
  `--sp-4`, no border, except a notice, which has a 4 px left edge in its status color.
- Fold: a panel or row whose header is a `<button aria-expanded>` (not `<details>`, so state is
  kept by the app). Header right side shows "Details ▾" / "Hide ▴" in quiet style.

## 7. Status: dots, badges, text

Status is always **dot plus words**; color never carries meaning alone.

| State | Dot (10 px circle) | Words color | Example |
|---|---|---|---|
| ok | filled `--ok-dot` | `--ok` | "Online", "All good" |
| warn | filled `--warn-dot` | `--warn` | "1 thing to check", "Waiting to join" |
| danger | filled `--danger` | `--danger` | "The home is offline", "Offline · seen 3 h ago" |
| off | filled `--off` | `--text-muted` | "Retired" |
| unknown | 2 px ring `--off`, empty inside | `--text-muted` | "Not known right now" |

Badge: pill, radius `--r-full`, `--fs-sm` 600, padding `2px var(--sp-2)`, bg `--<state>-bg`,
text `--<state>`. Neutral badge (a fact, not a state: "Close to the camera"): bg `--surface-2`,
text `--text`. Picture badge (on a photo): `--scrim` bg, white text, `--fs-sm`, radius
`--r-sm`, 6 px from the picture's corner.

## 8. Focus

`:focus-visible { outline: 2px solid var(--focus); outline-offset: 2px; }` on every focusable
thing, including cards (the ring goes around the whole card). Never `outline: none` without this replacement. After an action that removes
the focused thing (a card that becomes something else, a panel that closes), move focus to the
next sensible place, named in each screen's spec.

## 9. Page frame

- **Top bar** (every screen): height 52 px, bg `--bg`, 1 px bottom `--border`. Left: "Old Phone Home Cam"
  (`--fs-lg` 600, link to `/`). Right: the owner control ([01-home.md](01-home.md)), nothing else.
- **Banner slot**: directly under the top bar, full width, for connection problems only. A
  banner is a strip with the state's `-bg`, a dot, one line of `--fs-md` text and an optional
  second line in `--fs-sm`; `role="status"` (`role="alert"` for danger). Content does not jump:
  the banner pushes content down once; it doesn't slide.
- **Page title**: h1 in `--fs-xl` 600, `--sp-5` above, `--sp-3` below. `document.title` is
  "<page title> · Old Phone Home Cam".

## 10. Empty, error, loading

- **Empty**: a panel with a title (`--fs-lg` 600), one or two sentences that say what to do,
  and at most one action button (secondary). Never a bare "nothing here".
- **Error near an action**: `--danger` text under or beside the control, starting with "⚠ ",
  `role="alert"`. Format: "Couldn't <action>: <reason>. <what to do>." The user's input stays.
- **Page/connection error**: the banner (section 9), never a red line of text mixed into the
  content.
- **Loading**: skeletons in `--surface-2` with the final layout's sizes, pulsing opacity 1 to
  .6 over 1.2 s (static under reduced motion). Text "Connecting…" only if loading takes over
  1 s. No spinners. A busy button uses its "-ing…" label.
- **Done**: a short confirmation next to the action ("✓ Saved.", `--ok`, `role="status"`),
  gone after 4 s. No floating toasts.
- **Stale data**: when data can't be refreshed, it stays but every live state (online dots)
  turns "unknown" and a line says how old it is ("Showing what we saw at 14:02.").

## 11. Words

- Plain words a family member knows. Sentence case. No "please", no exclamation marks, no
  jargon, no internal names.
- Say what happened, then what to do: "The home computer isn't answering. Check that it's on."
- Fixed words for things:

| Use | Not |
|---|---|
| home computer | agent, the home's agent |
| server | cloud, relay (the owner chose to pay for it, the word is known) |
| camera | device, client |
| waiting to join / approve | pending |
| picture | still, snapshot |
| video | clip, recording segment |
| owner | admin |
| offline / online | disconnected / connected (for cameras) |
| home Wi-Fi | LAN, home network (in UI text) |
| secure address | HTTPS, certificate |

- Times: under a minute "just now"; then "5 min ago", "3 h ago"; older than 24 h, the day ("Sat
  12 Dec, 14:02"); clock times in 24 h ("14:02"), in the home's time zone. Sizes in GB, one
  decimal.
- In-progress labels end with "…" (U+2026). Lists of places join with commas and "and".
- Truncate single-line names with an ellipsis and put the full name in `title` and in the
  accessible name; let headings and sentences wrap.

## 12. Player (stage)

One player per screen, for live and past video.

- Box: `aspect-ratio: 16/9`, bg `#000` in both modes, radius `--r-md`, overflow hidden. It keeps
  its size before, during and after video (no jump). Video and pictures inside use
  `object-fit: contain`.
- **Badge on the picture**: SYSTEM §7 picture badge, top-left, 8 px in. Live: "● Live", the dot
  8 px `--live` with a 1.5 px white border (so it shows on the scrim over any picture). Past:
  "Today 15:02". The word carries the meaning; the dot only helps.
- **Message on the picture**: centred box, `max-width: min(20rem, 90%)`, bg `--scrim`, radius
  `--r-md`, padding `--sp-3 --sp-4`, white, centred text: title `--fs-md` 600, optional line
  `--fs-sm`, optional buttons. The picture under a message is dimmed by a 50% black layer. Shown
  after 1 s for "loading"/"connecting" kinds, at once for the rest.
- **On-picture button**: `--tap` tall, radius `--r-sm`, `--fs-md` 600, white text, transparent bg,
  1 px `rgba(255,255,255,.7)` border; hover `rgba(255,255,255,.15)` fill. Icon-only ones (full
  screen) are 44 × 44 with `--scrim` bg and an `aria-label`.
- Live has no time line (it's "now"), only full screen; past video has the app's own controls
  (02-camview), from 0:00. A stopped or frozen live picture is always dimmed and loses its badge.
- **Now bar**: the line under the player: what it shows (left) and the live toggle (right, fixed
  place). It replaces any "status line"; there is no catch-all message line.

## 13. Hour bar

A day at a glance and a way to jump in it. 24 equal columns (gap 2 px) in a 44 px tall area, then
a labels row (18 px, "00 06 12 18", `--fs-sm` muted). An hour with items: a bar from the bottom,
`6px + 32px × count / busiest`, `--accent`, top corners 2 px, inside a full-height `<button>`
("15:00, 4 videos"). Passed hour with none: 2 px `--border-strong` tick. Future hour: nothing. Now:
1 px `--text-muted` line. Hour in view: 3 px `--text` underline. Tap or drag jumps the list
(nearest hour with items); one tab stop with arrow keys. Its narrow columns are allowed because
the list beside it does the same job at full size.

## 14. List rows with a drawer

- Row: one `<button>`, grid `[picture] [text]`, gap `--sp-3`, padding `--sp-2`, radius `--r-md`,
  no border; hover `--surface`. Picture 16:9 (112 × 63 phone, 128 × 72 from 60rem), radius
  `--r-sm`, `cover`; missing: "No picture" `--fs-sm` muted on `--surface-2`.
- Selected row (the one on the player): `aria-current="true"`, bg `--surface`, 4 px `--accent`
  left edge, and a word in the text ("· Playing"), never colour alone.
- **Drawer**: only on the selected row, inside its rounded area: a wrapping row of `--tap`
  buttons (secondary; danger-secondary last). Actions on an item live here, not on every row.
- **Row message line**: `--fs-sm` under the row's text: progress muted, done `--ok` "✓ …" (4 s),
  error `--danger` "⚠ …" (until the next action on that row). It stays on its own row even when
  another row is selected.
- **Group heading**: `h3`, 32 px, sticky under whatever is sticky above it, bg `--bg`, 1 px
  `--border` bottom; left the group name (`--fs-sm` 600), right its count (`--fs-sm` muted).

## 15. Inline confirm

For anything that can't be undone (delete a video, remove a camera, remove a waiting camera). The
first button is replaced, in place, by: one sentence that names the thing and the effect
("Delete this video everywhere? It can't be undone."), then the danger button (verb only) and a
quiet "Cancel". The danger button never sits where the first button was, so a double tap can't
confirm. Focus moves to "Cancel"; Escape cancels and returns focus to the first button. Busy:
"Deleting…" / "Removing…", both disabled. Error: "⚠ Couldn't <verb>: <reason>. Try again." above
the buttons, confirm kept. No timer; it closes when the person moves on to something else.

## 16. Sub-screens and page notices

- **Sub-screen** (a screen opened from another, like camera settings): its own history entry; a
  quiet back button "‹ <parent name>" (`--tap`) above the h1; `document.title` "<h1> · Old Phone Home Cam";
  focus on the h1 on open, back on the button that opened it on return.
- **Page notice** (something the person should know on arrival, e.g. after an action took them
  here): a notice panel (SYSTEM §6, 4 px left edge in its tone) at the top of the content, line 1
  `--fs-md` 600, optional line 2 `--fs-sm`. One-off news (ok: "Desk was removed.") has a quiet
  "OK" that closes it and goes when the person leaves the screen; no timer. A notice about an
  ongoing state (danger: "The home is offline.") has no "OK" and goes when the state ends.

## 17. Login page

- A page that only asks for a secret has its own h1 ("Log in") and title ("Log in · Old Phone Home Cam"), and
  focus starts in its field.
- One column, top-aligned (never vertically centered, so a phone keyboard doesn't move it).
  - Phone (under 40rem wide, or under 30rem tall: a phone on its side): on `--bg`, no panel.
  - From 40rem: a centered `--surface` panel, `max-width: 24rem`.
- Password fields: a quiet "Show" / "Hide" button beside the field (`aria-pressed`); a hidden
  `autocomplete="username"` field when there is no name to type; "Caps Lock is on." as a hint.
- Limits are said as they are: tries left before a wait, then a countdown ("You can try again in
  8 s.") with the button disabled and that line as its reason.

## 18. A device that records

Any page or app that turns a device into a camera (the camera page, later the Android app and the
Linux camera's sign):

- While it records, it says so in three places: a badge on its picture ("● On" / "● Recording",
  `--live` dot), a status line in words, and the window or tab title ("● Camera on · Old Phone Home Cam").
  Off, the picture says "Not recording".
- Stopping is one tap, in view without scrolling, with no confirm ("Stop camera",
  danger-secondary); after it, a notice says the device isn't recording.
- When it stops by itself, a danger notice says why, in words.
- Waiting for the owner's approval is a state of its own, never shown as working.
- A device with no window of its own (the Linux camera) shows it on the desktop's bar instead
  (`homecamd tray`): a red dot while it records, a grey ring while homecam only runs there, an
  amber ring when the home doesn't answer; the menu's first line says which ("● Kitchen camera is
  on"), then "Stop camera" / "Start camera", the home's line and "Open the home's page". A
  notification says when it starts, with "Stop camera", and closes when it stops.
