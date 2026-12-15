# Login: states and edge cases

Every state the login can be in, with its exact words. Flow:
[Interaction_Flow_Spec.md](Interaction_Flow_Spec.md); layout:
[UX_Layout_Blueprint.md](UX_Layout_Blueprint.md).

## 1. Page states

| State | What shows | Focus | Said |
|---|---|---|---|
| Asking the server (first 1 s) | overview skeleton (SYSTEM §10) | none | nothing |
| Asking, over 1 s | skeleton + "Connecting…" | none | nothing |
| Server can't be reached | banner, warn: "Can't reach homecam right now. Trying again…" / "Check your internet. This page updates by itself." (as 01-home Playbook §1, as built after 02-camview C2-16); skeleton stays; **no form** | none | the banner (`role="status"`) |
| Not logged in, fresh visit | Blueprint §1 without notice C | password | nothing (the field's description gives the page line) |
| After "Log out" | notice C: "You logged out." | password | "Logged out." (polite) |
| Login ended while open | notice C: "Your login has ended. Log in again to keep watching." | password | the notice (polite) |
| Code step | Blueprint §3 | code | "Enter the 6-digit code from your authenticator app." (polite) |
| Logged in | the addressed screen | its h1 | "Logged in." (polite) |

## 2. Form messages

All errors use SYSTEM §5 and §10:
- `--fs-sm` `--danger`, starting "⚠ ";
- `role="alert"`, tied to the field with `aria-describedby`;
- the field gets `aria-invalid="true"` and a 2 px `--danger` border while the error is about it.

Wait, network and server errors are not about the field: no `aria-invalid`.

| Case | Text | Field after |
|---|---|---|
| Empty password | "⚠ Type the owner password." | kept (empty), focused, invalid |
| Wrong password, 3+ tries left | "⚠ That password didn't work. Check it and try again." | cleared, hidden, focused, invalid |
| Wrong password, 2 left | "⚠ That password didn't work. 2 more wrong tries and you'll have to wait." | same |
| Wrong password, 1 left | "⚠ That password didn't work. 1 more wrong try and you'll have to wait." | same |
| Wrong password, 0 left (each wrong try from now on waits) | "⚠ That password didn't work. From now on, each wrong try makes you wait a little longer." | same |
| Empty or short code | "⚠ Type the 6-digit code." | kept, focused, invalid |
| Wrong code | "⚠ That code didn't work. Codes change every 30 seconds; use the newest one." + the tries-left sentence when 2 or fewer are left | cleared, focused, invalid |
| Wait | "⚠ Too many wrong tries. You can try again in 8 s." (counts down; from 60 s "in 2 min", rounded up) | kept, editable; button disabled |
| Wait over | "You can try again now." (`--text-muted`, polite, no ⚠) | as it was |
| No answer (network) | "⚠ Couldn't reach the server. Check your internet and try again." | kept |
| Server error (5xx, or an answer the page can't read) | "⚠ The server had a problem. Try again in a moment." | kept |
| Caps Lock on (hint, not an error) | "Caps Lock is on." (`--fs-sm` muted) | n/a |

- A new try clears the error before sending.
- Typing doesn't clear it: errors change only on submit (SYSTEM §5).
- The raw reason of a failure goes to the console, never to the screen.

## 3. Edge cases

| Case | Behaviour |
|---|---|
| Very long host name | wraps anywhere (`overflow-wrap: anywhere`), never cut |
| Very long password (a manager's 64+ characters) | the field scrolls its text; nothing wraps |
| Paste | allowed in both fields; a pasted code with spaces or a dash ("123 456") is cleaned to digits before checking |
| Password manager fills the field | works like typing; with autofill and Enter, one submit |
| 200% text | the 40rem breakpoint is in rem, so the phone layout applies; the "Show" button stays beside the field down to 12rem of field, then wraps under it |
| 320 px wide | no sideways scroll; button full width |
| Landscape phone, keyboard up | under 30rem tall the phone layout applies with `--sp-3` at the top; the column is top-aligned, nothing is vertically centered, and the scroll to the focused field keeps the button under it in view (Blueprint §2) |
| Double submit (Enter twice, or a tap during busy) | ignored while busy (as today) |
| Leaves the page while busy | the answer is dropped. A right password still set the cookie, so the next visit is logged in |
| The code runs out during typing | the server accepts the code before and after (±30 s); a wrong code gets the message that says to use the newest |
| Clock wrong on the phone | doesn't matter: codes are checked by the server's clock |
| Two-step turned on while a code step is open | the step continues; turned off while open: the right password and any code log in |
| Login ends while a camera is playing | the camera view closes under the login (playback stops). The address is kept; after login it opens again at the same day (not the same video) |
| Unsaved settings when the login ends | the draft is kept in this tab (as 02-camview keeps drafts); after login, Settings shows it with "Not saved" |
| The server answers 200 but the connection then fails | the usual connection banner (01-home Playbook §1); the login doesn't come back unless the server says "not logged in" |
| Older server (no tries left, no code step) | "wrong password or code" → the wrong-password message without tries left; "too many wrong tries: wait N s" → the wait message; anything else → "server had a problem" |
| No JavaScript or no WASM | out of scope (the whole app needs it) |

## 4. Reduced motion, dark mode, print

- No motion on this page except the skeleton's pulse, which is static under
  `prefers-reduced-motion`.
- Dark mode: tokens only (Blueprint §5).
- Print: not designed.
