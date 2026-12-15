# Login: interaction flow

What happens on each action, in order, with focus and announcements. Layout:
[UX_Layout_Blueprint.md](UX_Layout_Blueprint.md); states and texts:
[EdgeCase_State_Playbook.md](EdgeCase_State_Playbook.md). Each change names the friction it
answers (`ux-spec.md` §18) or the decision (`decisions.md` Qn).

## 1. Arrive **[change, F-005, F-006, Q1, Q9, Q20]**

1. The page asks the server whether this browser is logged in (as today). Meanwhile: the overview
   skeleton, with "Connecting…" after 1 s.
2. The server can't be reached: the banner (Playbook §1), no form. The page keeps asking (as
   today); the form shows once the server answers "not logged in".
3. Not logged in:
   - the login replaces `main`;
   - `document.title` becomes "Log in · homecam";
   - focus goes to the password field, whose description reads the page line and the host:
     `aria-describedby` = line, host, hint, error.
4. Logged in: the home overview or the addressed screen, as today.

The address (`/watch#camera=…&day=…&settings`) is never rewritten by the login (Q18).

## 2. Step 1: the password **[change, F-003, F-014, Q6, Q8, Q10, Q16]**

1. Typing: nothing is checked. Caps Lock on, while the field has focus: "Caps Lock is on." under
   the field (read through `aria-describedby`, not announced on its own). It goes away when Caps
   Lock goes off or the field loses focus.
2. "Show": the field shows the text, and the button reads "Hide" (`aria-pressed="true"`); focus
   stays on the button. "Hide" reverses it. After each submit the field goes back to hidden.
3. Submit (Enter or "Log in"):
   - **Empty:** error "⚠ Type the owner password.", focus to the field, nothing sent.
   - **Otherwise:** the button reads "Logging in…" (disabled, `aria-busy`), the fields are
     `readonly`, and `POST /api/login {password}` is sent.
4. The answer (§3) leads to:
   - **Logged in** (§5);
   - **code needed** (§4);
   - **wrong password:**
     - the error with tries left (Playbook §2);
     - the field is cleared, shown as hidden, and focused;
     - the error is read out (`role="alert"`);
   - **wait:** the countdown (§6);
   - **failed:** the network or server error (Playbook §2). What was typed stays, and focus goes
     to the button.

## 3. The server's answers **[change: server, Q5, Q11, Q15]**

`POST /api/login {password, code?}`:

| Case | Status | Body (text) |
|---|---|---|
| right, no two-step (or right code) | 200 | `ok` + the cookie (as today: 30 days, HttpOnly, SameSite=Strict, Secure on HTTPS) |
| right password, two-step on, no code | 401 | `code needed`; this does **not** count as a wrong try |
| wrong password | 401 | `wrong password: n tries left`, where n = tries before waits start (5 − wrong tries, at least 0) |
| right password, wrong code | 401 | `wrong code: n tries left`; counts as a wrong try |
| waiting | 429 | `too many wrong tries: wait s s` |

Plain text, not JSON (changed at build): the Android app shows the server's body as it is when a
login fails, so the words stay readable there. A code typed with a space or a dash is accepted.

- The slow refusal (800 ms) and the doubling wait stay as they are.
- The home computer's owner login (home Wi-Fi panel, 01-home) answers with the same words in its
  reply (Q15).
- The page still reads an older server's "wrong password or code" (no tries left); any other
  answer is "failed".

## 4. Step 2: the code **[change, F-001, F-004, Q5]**

1. "code needed":
   - the form changes to the code step (Blueprint §3), and the polite region says "Enter the
     6-digit code from your authenticator app.";
   - focus goes to the code field;
   - the password is kept in memory only.
2. Submit:
   - not 6 digits: "⚠ Type the 6-digit code.", nothing sent;
   - otherwise `POST /api/login {password, code}`, with the busy state as in step 1.
3. Wrong code: "⚠ That code didn't work. Codes change every 30 seconds; use the newest one." plus
   the tries-left part (Playbook §2). The field is cleared and focused.
4. "Use another password": back to step 1. The password is forgotten, and the field is empty and
   focused.
5. A wait or a failure behaves as in step 1.

## 5. Logged in **[change, F-005, F-012, Q17, Q18]**

1. The cookie is set, and the page connects (as today).
2. The screen the address names shows: the overview, a camera, a day or that camera's settings.
3. The polite region says "Logged in." Focus goes to that screen's h1 (`tabindex="-1"`:
   `#page-title` or `#cam-title`), and the title becomes that screen's.
4. The password and code are cleared from memory.

## 6. Waiting **[change, F-002, Q12]**

1. On a "wait" answer, the error line reads "⚠ Too many wrong tries. You can try again in 8 s."
   (minutes from 60 s: "in 2 min"). It is announced once (assertive, via `role="alert"`).
2. "Log in" is disabled; the error line is its visible reason (`aria-describedby` on the button).
3. The count goes down each second in the text, without announcing each change.
4. At 0:
   - the line reads "You can try again now." (`--text-muted`, not danger), announced politely;
   - the button is enabled;
   - focus goes to the field if it was on the disabled button.
5. The fields stay editable during the wait. Reloading the page keeps no count; the server answers
   "wait" again if needed.

## 7. Forgot the password **[change, F-009, Q14]**

"Forgot the password?" is a quiet `<button aria-expanded>`. Opened, it shows one line under it:
"Whoever set up homecam can set a new owner password on the server." Pressing it again closes
the line. Focus stays on the button.

## 8. Logged out, login ended **[change, F-012, Q18]**

- **"Log out"** (owner, outside):
  1. the server ends the login (as today);
  2. the login replaces `main`, with the notice "You logged out.";
  3. focus goes to the password field, and "Logged out." is said politely (as today);
  4. the address goes back to `/watch` (logging out is leaving).
- **The login ended while the page was open** (the cookie expired, or another device logged out
  everywhere in the future):
  1. the login replaces `main` with the notice "Your login has ended. Log in again to keep
     watching.";
  2. the address is kept;
  3. focus goes to the password field, and the notice is announced politely;
  4. after the login, §5 returns to the same camera, day or settings. Settings with unsaved
     changes keep their draft (as the camera view's settings already keep drafts across leaving).
- **Fresh visit:** no notice.

## 9. Keyboard and screen reader summary

- Tab order:
  - step 1: homecam, password, Show, Log in, Forgot the password?;
  - step 2: homecam, code, Log in, Use another password, Forgot the password?.
- Enter submits from any field. Escape does nothing on this page (there is nothing to close; the
  home Wi-Fi panel keeps its Escape).
- Announcements:
  - errors: `role="alert"`;
  - "Logged in.", "Logged out.", "You can try again now." and the code-step prompt: polite.
