# Login

`/watch` from outside the home, not logged in. The page asks for the owner password (and the
6-digit code when two-step login is on), then gives back the screen the address asked for. It has
no address of its own. Follows [SYSTEM.md](SYSTEM.md), §17 in particular.

## Principles

- One column, one job: the h1 "Log in", the host, one field, one button. Top-aligned, never
  vertically centered, so a phone keyboard doesn't move it.
- The h1 is "Log in", not "Owner log in"; the label "Owner password" says who. Family members with
  the password read it as theirs.
- Limits are said as they are: tries left before a wait, then a countdown with the button disabled
  and that line as its reason.
- The page gives back what it took: after a login that ended, the same camera, day and even an
  unsaved settings draft come back. The address is never rewritten by the login.
- Every message says what happened and what to do. The raw reason of a failure goes to the console,
  never to the screen.

## Layout

Order in the DOM = reading order = tab order:

1. Top bar (SYSTEM §9), nothing on the right.
2. Banner slot: only when the server can't be reached; then there is no form.
3. Notice (SYSTEM §16 page notice, info tone): only after "Log out" or when the login ended.
4. h1 "Log in"; line "Watch your home from anywhere." (muted); host "on <page host>" (`--fs-sm`
   muted, wraps anywhere).
5. Form: label "Owner password"; the field with a quiet "Show" / "Hide" beside it; Caps Lock hint;
   error; "Log in" (primary, full width); "You stay logged in on this device for 30 days."
   (`--fs-sm` muted).
6. Footer: "At home on the home Wi-Fi? You can watch there without logging in." and a quiet
   "Forgot the password?" that opens one line: "Whoever set up Old Phone Home Cam can set a new owner password
   on the server."

- **Phone** (under 40rem wide, or under 30rem tall): straight on `--bg`, no panel; `--sp-5` under
  the top bar (`--sp-3` under 30rem tall).
- **Desktop**: a centered `--surface` panel, `max-width: 24rem`, `--sp-7` from the top; the notice
  sits above the panel; the footer is inside it under a 1 px `--border` rule.
- The breakpoints are in rem, so 200% text gets the phone layout. A phone on its side gets it too:
  the keyboard takes half the height. The fields have a bottom scroll margin of `--tap` + `--sp-5`,
  so the scroll to a focused field also brings the button under it into view.

**Code step** (after a right password, when the server asks): the form becomes "Enter the 6-digit
code from your authenticator app.", label "Code", a 9rem field (`--fs-lg`, tabular), "Log in", and
a quiet "Use another password". The h1, host and footer stay; the password is kept in memory only.

**Fields**: password `autocomplete="current-password"`, no autocapitalize or spellcheck; before
it a hidden `autocomplete="username"` field with "owner" (clipped, not `display:none`, out of the
tab order). Code: `inputmode="numeric"`, `autocomplete="one-time-code"`, `maxlength="7"` (6
digits and a space or dash). "Show": `type="button"`, `aria-pressed`, text, no icon.

## Behaviour

**Arrive.** The page asks the server whether this browser is logged in: skeleton, "Connecting…"
after 1 s. Can't reach: the banner, and it keeps asking. Not logged in: the login replaces `main`,
the title is "Log in · Old Phone Home Cam", focus goes to the password field, whose description reads the
line, the host, the hint and the error.

**Password.** Nothing is checked while typing; errors change only on submit. "Show" toggles the
text and keeps focus; after each submit the field goes back to hidden. Submit: empty → error,
nothing sent; else the button reads "Logging in…" (disabled, `aria-busy`), the field is read-only,
and the password is sent. A second Enter while busy does nothing.

**Answers** from `POST /api/login {password, code?}`: a refusal is a code with its details
(`Reason` in the `protocol` crate), and each app shows its own words for it:

| Case | Status | Body |
|---|---|---|
| right (and right code, or no two-step) | 200 | `ok` + the cookie (30 days, HttpOnly, SameSite=Strict, Secure on HTTPS) |
| right password, code needed | 401 | `{"code": "code_needed"}` (not a wrong try) |
| wrong password | 401 | `{"code": "wrong_password", "left": n}` (5 − wrong tries, at least 0) |
| wrong code | 401 | `{"code": "wrong_code", "left": n}` (a wrong try) |
| waiting | 429 | `{"code": "wait", "seconds": s}` |

The refusal is slowed (800 ms) and the wait doubles with each wrong try past the limit. The home
computer's owner panel answers with the same codes. A code with a space or dash is accepted.

**Wrong.** The error with the tries left; the field is cleared, hidden and focused. **Failed**
(network, server): the error; what was typed stays; focus on the button.

**Code.** On `code_needed` the code step shows, its line is said politely and focus goes to the
code field. Not 6 digits → error, nothing sent. Wrong → error, field cleared and focused. "Use
another password" → back to an empty, focused password field (the password is forgotten).

**Wait.** The line counts down each second without announcing each change; "Log in" is disabled
and described by it; the fields stay editable. At 0: "You can try again now." (muted, polite), the
button enables, and focus goes to the field if it was on the button. Nothing is kept across a
reload; the server says "wait" again if needed.

**Logged in.** The screen the address names shows (overview, camera, day, settings); "Logged in."
is said; focus goes to that screen's h1; the password and code are cleared from memory.

**Log out** (owner, outside): the server ends the login; the login shows with "You logged out.";
"Logged out." is said; the address goes back to `/watch`. **Login ended** while the page was open:
the login shows with "Your login has ended. Log in again to keep watching." (said politely); the
address is kept; after the login, the same camera and day come back (not the same video), and
unsaved settings come back with "Not saved". **Fresh visit**: no notice.

## Words

| Case | Text |
|---|---|
| Can't reach (banner, warn) | "Can't reach the server right now. Trying again…" / "Check your internet. This page updates by itself." |
| Empty password | "⚠ Type the owner password." |
| Wrong, 3+ tries left | "⚠ That password didn't work. Check it and try again." |
| Wrong, 2 left / 1 left | "⚠ That password didn't work. 2 more wrong tries and you'll have to wait." / "…1 more wrong try and you'll have to wait." |
| Wrong, 0 left | "⚠ That password didn't work. From now on, each wrong try makes you wait a little longer." |
| Empty or short code | "⚠ Type the 6-digit code." |
| Wrong code | "⚠ That code didn't work. Codes change every 30 seconds; use the newest one." + the tries-left sentence when 2 or fewer are left |
| Wait | "⚠ Too many wrong tries. You can try again in 8 s." (from 60 s: "in 2 min", rounded up) |
| Wait over | "You can try again now." (muted, no ⚠) |
| No answer | "⚠ Couldn't reach the server. Check your internet and try again." |
| Server error or unreadable answer | "⚠ The server had a problem. Try again in a moment." |
| Caps Lock (hint) | "Caps Lock is on." |

Fixed words: "Log in" (not Sign in), "owner password", "the 6-digit code", "authenticator app"
(never TOTP, OTP, 2FA), "Your login has ended" (not session expired), "You stay logged in on this
device" (not session, cookie).

## Accessibility

- Tab order: step 1: Old Phone Home Cam, password, Show, Log in, Forgot the password?; step 2: Old Phone Home Cam,
  code, Log in, Use another password, Forgot the password?. Enter submits from any field; Escape
  does nothing here.
- Errors: `role="alert"`, tied with `aria-describedby`; the field gets `aria-invalid` and a 2 px
  `--danger` border while the error is about it. Wait, network and server errors are not about the
  field: no `aria-invalid`.
- Polite: "Logged in.", "Logged out.", "You can try again now.", the code-step line, the
  login-ended notice.
- "Forgot the password?" is a `<button aria-expanded>`; focus stays on it.
- No motion except the skeleton's pulse (static under reduced motion).
