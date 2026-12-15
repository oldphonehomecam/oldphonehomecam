# Login: layout blueprint

What goes where, and how big. Tokens and components are from [SYSTEM.md](../SYSTEM.md); this
file adds only what the login needs (SYSTEM §17). Decisions: [decisions.md](decisions.md).

## 1. Zones

```
┌──────────────────────────────────────────────┐
│ homecam                                      │  A  top bar (SYSTEM §9), nothing on the right
├──────────────────────────────────────────────┤
│        (banner slot, only when the server    │  B  banner: can't reach (SYSTEM §9)
│         can't be reached; then no form)      │
│                                              │
│   ┃ Your login has ended. Log in again to    │  C  notice (only after a login ended or Log out)
│   ┃ keep watching.                           │
│                                              │
│   Log in                                     │  D  h1 --fs-xl
│   Watch your home from anywhere.             │     line --fs-md muted
│   on homecam.example.com                     │     host --fs-sm muted
│                                              │
│   Owner password                             │  E  form
│   [••••••••••••••••••••••••••••••]  [ Show ] │
│   Caps Lock is on.                           │     (hint, only while on)
│   ⚠ That password didn't work. Check it and  │     (error, only after a try)
│     try again.                               │
│   [          Log in          ]               │     primary, full width
│   You stay logged in on this device for      │     --fs-sm muted
│   30 days.                                   │
│                                              │
│   At home on the home Wi-Fi? You can watch   │  F  footer lines, --fs-sm muted
│   there without logging in.                  │
│   Forgot the password?                       │     quiet button → one line
└──────────────────────────────────────────────┘
```

Order in the DOM = reading order = tab order: A, B, C, D, E, F.

## 2. Sizes and spacing

| Part | Phone (< 40rem wide, or < 30rem tall) | Desktop |
|---|---|---|
| Column | full content width (`main` padding `--sp-4`), no panel background | centered, `max-width: 24rem`, `--surface` panel, `--r-lg`, padding `--sp-5` |
| Top of column | `--sp-5` under the top bar (or banner); `--sp-3` when the screen is under 30rem tall (a phone on its side) | `--sp-7` |
| Notice C | full column width, SYSTEM §6 notice, info tone (`--surface`, with its accent edge, shows on `--bg` in light and dark; on desktop it sits above the panel, outside it) | same, above the panel, `margin-bottom: --sp-4` |
| h1 | `--fs-xl` 600, `margin: 0 0 --sp-1` | same |
| Line | `--fs-md` `--text-muted` | same |
| Host | `--fs-sm` `--text-muted`, `overflow-wrap: anywhere`, `margin-bottom: --sp-5` | same |
| Field row | label (SYSTEM §5) above; then a row: input `flex: 1` + "Show" quiet button (`min-width: --tap`, `--sp-2` gap) | same |
| Hint / error | SYSTEM §5, under the field row, `--sp-1` above | same |
| Button | primary, `width: 100%`, `margin-top: --sp-4` | same |
| Session line | `--fs-sm` muted, `--sp-2` above | same |
| Footer F | `margin-top: --sp-6`; two blocks `--sp-3` apart; "Forgot the password?" quiet, `min-height: --tap`, left aligned | inside the panel, under a 1 px `--border` rule with `--sp-5` above |

The breakpoint `40rem` follows the text size (rem), so at 200% text a desktop browser gets the
phone layout. A screen under 30rem tall (a phone on its side) gets the phone layout too, whatever
its width: the keyboard takes about half of it. The password and code fields
have `scroll-margin-bottom` of `--tap` + `--sp-5`, so the browser's scroll to the focused field
also brings the Log in button under it into view.

## 3. The code step (two-step login on)

After a right password when the server asks for the code, zone E becomes:

```
│   Enter the 6-digit code from your           │  line --fs-md (replaces "Watch your home…" focus)
│   authenticator app.                         │
│                                              │
│   Code                                       │  label
│   [ 123456 ]                                 │  input, width 9rem, --fs-lg, tabular-nums,
│                                              │  letter-spacing .1em
│   ⚠ That code didn't work. Codes change      │  error (only after a try)
│     every 30 seconds; use the newest one.    │
│   [          Log in          ]               │  primary, full width
│   Use another password                       │  quiet, back to step 1
```

- The h1 stays "Log in"; the host line stays.
- The password is not shown again (it is kept in memory until the step ends).
- Footer F stays.

## 4. Field details

- Password input: `type=password` (or `text` while shown), `autocomplete="current-password"`,
  `autocapitalize="none"`, `spellcheck="false"`, `--fs-md` (16 px, no phone zoom).
- Hidden username before it: `type=text`, `autocomplete="username"`, value "owner", `readonly`,
  `tabindex="-1"`, `aria-hidden="true"`, visually hidden (the `sr`-style clip, not
  `display:none`, which managers ignore).
- Code input: `type=text`, `inputmode="numeric"`, `autocomplete="one-time-code"`,
  `pattern="[0-9]*"`, `maxlength="7"` (6 digits, and room for a space or dash in "123 456").
- "Show" / "Hide": quiet button, `type="button"`, `aria-pressed`, `aria-controls` the input;
  text, no icon.

## 5. Dark mode, contrast

The SYSTEM tokens only. The phone layout puts the form straight on `--bg`, and the notice C keeps
`--surface` there; its accent edge sets it apart. All text pairs are in SYSTEM §1's computed table: muted on
bg 6.3 / 7.9, danger on bg (error) about 6, accent fill 6.3 / 8.3.
