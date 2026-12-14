# homecam visual system

Set by the Home overview (01-home, 2026-12-13). Every screen follows it. If a screen needs
something new, add it here and keep it short. All values are CSS variables on `:root` in
`web/style.css`, with dark values in `@media (prefers-color-scheme: dark)`. No web fonts, no icon
fonts, no libraries: system fonts, Unicode, small inline SVG.

## 1. Color tokens

| Token | Light | Dark | Use |
|---|---|---|---|
| `--bg` | `#ffffff` | `#121418` | page |
| `--surface` | `#f5f6f8` | `#1b1e24` | status card, panels, notices, empty states |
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
| `--danger` / `--danger-bg` | `#b3261e` / `#fdecea` | `#ff8b82` / `#33191a` | errors, offline home, delete |
| `--on-danger` | `#ffffff` | `#0b1526` | text on `--danger` fill |
| `--off` | `#7d8794` | `#8a939f` | offline / unknown dot |
| `--focus` | `#1d5fb4` | `#7cb0ff` | focus ring |
| `--scrim` | `rgba(0,0,0,.65)` | same | badge on a picture (white text) |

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
  (cards), `--r-lg 14px` (status card, panels, empty states), `--r-full 999px` (dots, badges).
- Touch: `--tap 44px` on `(pointer: coarse)`, `36px` otherwise. Every button, link-button, fold
  summary and checkbox row is at least `--tap` tall and wide. Gap between adjacent targets at
  least `--sp-2`.
- No shadows. Separation comes from `--border` and `--surface`.
- Motion: only the skeleton pulse and fold open; both off under `prefers-reduced-motion`.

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
- Panel (status card, notices, forms, empty states): `--surface`, radius `--r-lg`, padding
  `--sp-4`, no border, except a notice, which has a 4 px left edge in its status color.
- Fold: a panel or row whose header is a `<button aria-expanded>` (not `<details>`, so state is
  kept by the app). Header right side shows "Details ▾" / "Hide ▴" in quiet style.

## 7. Status: dots, badges, text

Status is always **dot plus words**; color never carries meaning alone.

| State | Dot (10 px circle) | Words color | Example |
|---|---|---|---|
| ok | filled `--ok-dot` | `--ok` | "Online", "All good" |
| warn | filled `--warn-dot` | `--warn` | "1 thing to check", "Waiting to join" |
| danger | filled `--danger` | `--danger` | "The home is offline" |
| off | filled `--off` | `--text-muted` | "Offline · seen 3 h ago" |
| unknown | 2 px ring `--off`, empty inside | `--text-muted` | "Not known right now" |

Badge: pill, radius `--r-full`, `--fs-sm` 600, padding `2px var(--sp-2)`, bg `--<state>-bg`,
text `--<state>`. Picture badge (on a photo): `--scrim` bg, white text, `--fs-sm`, radius
`--r-sm`, 6 px from the picture's corner.

## 8. Focus

`:focus-visible { outline: 2px solid var(--focus); outline-offset: 2px; }` on every focusable
thing, including cards (the ring goes around the whole card). Never `outline: none` without this replacement. After an action that removes
the focused thing (a card that becomes something else, a panel that closes), move focus to the
next sensible place, named in each screen's spec.

## 9. Page frame

- **Top bar** (every screen): height 52 px, bg `--bg`, 1 px bottom `--border`. Left: "homecam"
  (`--fs-lg` 600, link to `/`). Right: the owner control (see 01-home), nothing else.
- **Banner slot**: directly under the top bar, full width, for connection problems only. A
  banner is a strip with the state's `-bg`, a dot, one line of `--fs-md` text and an optional
  second line in `--fs-sm`; `role="status"` (`role="alert"` for danger). Content does not jump:
  the banner pushes content down once; it doesn't slide.
- **Page title**: h1 in `--fs-xl` 600, `--sp-5` above, `--sp-3` below. `document.title` is
  "<page title> · homecam".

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
- Fixed words for things (also see `01-home/Information_Architecture_Taxonomy.md`):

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

- Times: under a minute "just now"; then "5 min ago", "3 h ago"; older than 24 h, the day ("Sat
  12 Dec, 14:02"); clock times in 24 h ("14:02"), in the home's time zone. Sizes in GB, one
  decimal.
- In-progress labels end with "…" (U+2026). Lists of places join with commas and "and".
- Truncate single-line names with an ellipsis and put the full name in `title` and in the
  accessible name; let headings and sentences wrap.
