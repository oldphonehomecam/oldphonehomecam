# Login (`/watch` from outside, logged out): UX spec

Descriptive spec of the screen as it is on 2026-12-14 (styled with the SYSTEM.md tokens, not yet
redesigned). It says what the screen does and what is not known. It does not judge or propose;
the redesign step does that.

## Evidence Base

- **Evidence given:** code `web/src/watch/mod.rs` (`Login`, `connect`, `Watch`, `owner_control`, `Connection::run`, `is_owner`, `reason`, `Screen::new`), `web/src/util.rs` (`fetch_text`), `web/src/main.rs` (frame), `web/index.html`, `web/style.css`; the server's answers `crates/homecamd/src/cloud/mod.rs` (`login`, `logout`, `me`), `crates/homecamd/src/common/auth.rs` (`Limiter`, `verify_totp`), the agent's `crates/homecamd/src/home/lan.rs` (`act`, `login`), `crates/homecamd/src/bin/homecamd-server.rs` (usage); docs `QA-SPECS.md` (C8, C9, E1-E3, I1), `ARCHITECTURE.md`, `README.md`, `docs/design/SYSTEM.md`, `docs/design/01-home/` (which already redesigned the home Wi-Fi panel).
- **Screenshots:** a states script (`scratchpad/login-states.mjs`, full-size PNGs in `scratchpad/design/shots/03-login-states/`), cited **[S:name]**. Small copies in `evidence/`: `out-desktop`, `out-mobile`, `out-mobile-dark`, `out-busy-mobile`, `out-wrong-mobile`, `lan-panel-desktop`.
- **Observed vs. code-only:**
  - **Observed:**
    - the form, light and dark, desktop 1280 and phone 390, including the first paint at 150 ms;
    - an empty submit;
    - the busy button, a wrong password, and five more wrong tries up to the server's wait message ("Wait 1 s");
    - a right password with an empty code;
    - Log out back to the form;
    - the session cookie removed, then a reload on a camera address, then login there;
    - for comparison, the home Wi-Fi panel: open, Escape, a wrong password, 7 wrong tries, Cancel, the right password, reload, Log out.
  - **Code-only:**
    - two-step login switched on (the test server has no code set);
    - the agent refusing during its wait;
    - a network failure or server error during login;
    - the server unreachable before login;
    - a login that ends mid-visit (the cookie expiring while the page is open);
    - a failed Log out.
- **Changes to the test home:** none kept. Wrong tries were followed by a right login, which clears the server's count for this address (`auth.rs:150`).
- **User research:** none exists. No interviews, recordings, tickets or analytics. Every claim about people is tagged.
- **Coders:** no subagents. The designer read the code directly, so the ownership ledger is this thread for every section.

---

## 1. Feature Overview

The login screen is what `/watch` shows from outside the home when this browser has no owner
login. It is one panel titled "Owner log in" with:
- the line "Log in to watch your home from anywhere.";
- a password field;
- a "Code" field with the hint "Only if two-step login is on.";
- a "Log in" button.

The panel sits under the top bar, which shows only "homecam" [S:out-mobile].

- **Entry points:**
  - opening `/watch` (or a `/watch#camera=…` address) on the server with no valid login cookie: `/api/me` answers `owner: false`, `connect` returns `"login"`, and `need_login` turns true (`mod.rs:289-291, 883-886`);
  - "Log out" in the top bar (`mod.rs:425-433`);
  - a login that ends while the page is open: the socket closes, the reconnect finds `owner: false`, and the same path runs (code-only).
- **Scope:** the panel (heading, line, two fields with labels, the hint, the error line, the button) and the top bar in its logged-out form.
- **Exit point:** a right password (and code, if one is set). The server sets a 30-day cookie, the page connects, and the home overview replaces the panel, or the camera view if the address named one (`mod.rs:369`, `cloud/mod.rs:246-259`) [S:out-in-mobile]. There is no other way out: no link to the home network, no help, no back.
- **Object level:** page level. The whole page becomes the login; nothing else renders (`mod.rs:368-372`; the overview's homes are empty while logged out, `mod.rs:429-431`).

Through the human lens, the screen is a **closed front door with one keyhole**. There is nothing
behind it to glance at, no name of the home, no camera. The page asks for one secret and gives
nothing back until it gets it. Through the engineering lens:
- one Leptos component, `Login`, is reused with `lan=false`;
- the page swaps it in or out on a single boolean, `need_login`;
- the server proves the session with an HttpOnly cookie that the page can't read, and `/api/me`
  is the page's only way to ask whether it is logged in.

## 2. Feature Context (IA)

```
homecam
├─ /             start page (home network)                         05-start
├─ /camera       this device as a camera                           04-camera
└─ /watch
   ├─ home Wi-Fi (agent's page): watch without login
   │   └─ "Owner log in" (top bar) → panel above the overview      01-home §7 (redesigned)
   └─ outside (server's page)
       ├─ logged out → THE LOGIN SCREEN (this spec)                03-login
       └─ logged in  → home overview / camera view / settings      01-home, 02-camview
```

- The same component also serves the home Wi-Fi panel (`lan=true`). There it has no Code field, it
  has a Cancel button, the password field gets focus, and the line reads "The owner can approve
  new cameras and choose where video is kept." (`mod.rs:937-943, 1008, 1015, 1025`)
  [S:lan-panel-desktop]. The home overview's redesign owns that panel (01-home Blueprint §3,
  Interaction §7); this spec cites it only for comparison.
- Outside, the owner is the only person who can watch at all: the server has no viewer login
  (`connect` returns `"login"` for any non-owner outside, `mod.rs:289-291`; ARCHITECTURE.md: one
  owner password per home).
- The Android app has its own login form (server, password, code; `MainActivity.kt:91-107`),
  covered by 06-android.

## 3. User Journey

The steps up to the entry point, for the owner opening the outside address on a phone:

| Step | See | Think (tagged) | Do | Response |
|---|---|---|---|---|
| 1 | A bookmark, a home-screen icon or a typed address | "I want to check the house." `Inferred` | Opens the server's `/watch` | `index.html` loads; title "homecam" (`index.html:7`) |
| 2 | Within about 150 ms on the test server: the panel [S:out-first-paint-mobile]. On a slow link: a skeleton first, then "connecting" after 1 s (`mod.rs:319-323, 371-373`, code-only) | "It wants the password." `Inferred` | Taps the password field (focus is not placed there, `mod.rs:937` runs only for `lan`) | The phone keyboard opens |
| 3 | "Code / Only if two-step login is on." | Whether they know if two-step is on: `Unknown` | Types the password; leaves Code empty or types it | Nothing until submit |
| 4 | "Log in" | `Inferred`: done | Enter or "Log in" | The button reads "Logging in…", disabled [S:out-busy-mobile] |
| 5 | The home overview (title "Test home · homecam") [S:out-in-mobile] | `Inferred`: in | Goes on to a camera | Nothing announces the login; focus is on the page body (observed) |

For a family member who is not the owner: the same page, and the same password if the owner
shared it. There is no other way in from outside (§10). Whether the owner shares the password is
`Unknown`.

## 4. User Context

| Aspect | Value | Provenance | Source |
|---|---|---|---|
| Role | The owner, the only account outside | System fact | `mod.rs:289-291`; ARCHITECTURE.md:226 |
| Other people | Family members, "non-technical members too, mostly on a phone" | Evidenced (the owner's brief) | design brief, docs/design/README.md |
| Frequency | Once per browser per 30 days (the cookie's life), plus after each Log out | System fact | `cloud/mod.rs:246, 258` |
| Device | Mostly a phone | Evidenced (brief), not measured | design brief |
| Goal | See the house from away: live, or what happened | Inferred | README.md:60 |
| Knows the password | The owner set it on the server (`homecamd-server password`); whether others know it | Unknown | `homecamd-server.rs:19` |
| Knows about two-step | Only if the owner ran `homecamd-server totp` and added it to an authenticator app | Inferred | `homecamd-server.rs:20, 70-74` |
| Mental model of "owner" | Whether "Owner log in" reads as "for me" to a family member | Unknown | none |
| Environment | Away from home, possibly hurried after an alert or a worry | Inferred | none |
| Password manager | Whether the owner uses one; the field has `autocomplete="current-password"` and there is no username field | Unknown (use); system fact (markup) | `mod.rs:1011` |

## 5. Screen Context

- The panel is the only thing in `main`. On desktop it is a 448 px card (`max-width: 28rem`) at the
  left of a 992 px column, and the rest of the page is empty [S:out-desktop]. On a phone it fills
  the width (358 px) [S:out-mobile].
- The top bar shows only "homecam": the owner control is `None` while `need_login` is true
  (`mod.rs:400-401`). No banner shows unless the connection fails.
- The page title stays "homecam" (`index.html:7`). Nothing names the home or the server. A server
  with several homes logs the owner into all of them at once (`mod.rs:375-387`).
- What is behind the panel is not loaded at all: the homes list is empty and the overview renders
  nothing (`mod.rs:429-431, 368-388`).

## 6. Feature Anatomy

Top to bottom, phone 390 px [S:out-mobile]; measures from the states script:

| Part | Content | Engineering |
|---|---|---|
| Top bar | "homecam" link | `main.rs:298`; 53 px tall |
| Panel | `form.panel.login`, `novalidate` | `mod.rs:1006`; `--surface`, `--r-lg`, padding `--sp-4`, `margin-top: --sp-4`, max 28rem (`style.css:120, 125`); 358 × 321 at 16,69 |
| Heading | "Owner log in", `h2` | `mod.rs:1007`; 326 × 23 |
| Line | "Log in to watch your home from anywhere.", `.hint` (`--fs-sm`, muted) | `mod.rs:1008`; `style.css:45-46` |
| Password | label "Owner password" (600); `input#owner-pw type=password autocomplete=current-password`, `aria-describedby="owner-err"`, `aria-invalid` | `mod.rs:1009-1013`; 326 × 44 |
| Code | label "Code"; `input#owner-code` (text, `inputmode=numeric`, `autocomplete=one-time-code`), hint "Only if two-step login is on." | `mod.rs:1015-1020`; 326 × 44 |
| Error line | `p.field-error#owner-err role=alert`, hidden when empty | `mod.rs:1022`; `style.css:50-52` |
| Button | "Log in" (primary, `type=submit`); busy "Logging in…", disabled, `aria-busy` | `mod.rs:1024`; 82 × 44 |

There is no show-password control, no "forgot" link, no "keep me logged in" choice and no link
to the home network page. Each of these was searched in `mod.rs:926-1029` and `main.rs`, and is
`Absent`.

## 7. Interaction Flow

1. **Arrive** (`Connection::run` → `connect`, `mod.rs:284-295`): `GET /api/me`.
   - `{owner:false}` and not the agent's page: `Err((Some(false),"login"))`, then `need_login = true`, and the panel shows (`mod.rs:883-886`). No focus is moved.
   - `/api/me` fails (server unreachable): `Err((None, e))` goes to the warn banner "Can't reach homecam right now. Trying again…" over the skeleton, and the login is not shown (`mod.rs:888-900`, code-only).
2. **Type.** The fields hold their text in signals (`mod.rs:1013, 1018`). Nothing is checked while
   typing (`novalidate`, no `required`).
3. **Submit** (Enter in either field, or "Log in"; `mod.rs:944-991`):
   - a second submit while busy is ignored (`mod.rs:946`);
   - `POST /api/login {password, code}` (`mod.rs:961-962`). The server:
     1. checks the wait for this address (`cloud/mod.rs:231-234`);
     2. checks the password, and the code only if one is set (`:239`);
     3. records the try (`:240`);
     4. when wrong, sleeps 800 ms and answers 401 "wrong password or code" (`:241-244`);
     5. when right, sets the cookie and answers "ok" (`:245-259`).
4. **Right:** the error and the password are cleared, and `on_done` runs `conn.start()`
   (`mod.rs:966-970, 369`). The connection restarts, `/api/me` says owner, and the overview loads
   (or the camera the address names). No announcement; focus stays where the browser leaves it
   (observed: `BODY`).
5. **Wrong** (`mod.rs:972-986`):
   - the error line shows;
   - the password is cleared and gets focus;
   - the Code keeps its text.
6. **Waiting** (429): "⚠ Too many wrong tries. Wait <n> s, then try again." The password is kept,
   because the error doesn't start with "wrong password" (`mod.rs:973-975, 982`).
7. **Other failures:** "⚠ Couldn't log in: <reason>. Try again." (`mod.rs:975-976`).
8. **Log out (from the logged-in page):**
   1. `POST /api/logout` (`mod.rs:425`);
   2. stop the connection, clear the homes, `need_login = true`, and announce "Logged out."
      politely (`mod.rs:427-433`);
   3. an open camera view closes and the address becomes `/watch` (`mod.rs:556-563`).

   Observed: the form back, focus on `BODY`.

## 8. State Specification

The panel's own state is four signals: `pw`, `code`, `err` and `busy` (`mod.rs:931-934`). The page
decides whether the panel exists at all:

| State | Trigger | What shows | Exits |
|---|---|---|---|
| Not known yet | page load; `need_login=false`, `loaded=false` | skeleton; after 1 s its "connecting" form if no banner (`mod.rs:371-373, 319-323`) | → Logged out, → Logged in, → Can't reach |
| Can't reach | `/api/me` fails | skeleton + warn banner "Can't reach homecam right now. Trying again…" / "Check your internet. This page updates by itself." Retries with backoff to 30 s (`mod.rs:888-900`); no login form | → Logged out / in when it answers |
| Logged out, idle | `need_login=true` | the panel, empty, no error [S:out-mobile] | submit → Busy |
| Busy | submit | "Logging in…" disabled, `aria-busy=true`; fields still editable [S:out-busy-mobile] | → Logged in / Wrong / Waiting / Failed |
| Wrong | 401 | error "⚠ That password or code didn't work. After 5 wrong tries, wait a few minutes before trying again."; password cleared and focused; `aria-invalid=true` on the password only [S:out-wrong-mobile] | submit → Busy |
| Waiting | 429 | "⚠ Too many wrong tries. Wait 1 s, then try again." (observed after the 6th try); password kept | submit → Busy (another 429 if still waiting) |
| Failed | network or other error | "⚠ Couldn't log in: <reason>. Try again." (code-only) | submit → Busy |
| Logged in | 200 | the panel is removed; the overview or camera view loads | Log out → Logged out (with "Logged out.") |
| Login ended mid-visit | socket closes; reconnect finds no login | the panel replaces every screen; an open camera closes, address → `/watch` (`mod.rs:556-563`, code-only) | as Logged out |

- The error stays shown while the person types. It clears only on a success (`mod.rs:967`) or, in
  the home Wi-Fi panel, on Cancel (`mod.rs:994`).
- `aria-invalid` follows "an error is shown" for the password field whatever the cause, including
  the wait and network messages (`mod.rs:1004, 1011`). The Code field never gets `aria-invalid`.
- Interrupted: leaving the page mid-request drops the answer. A cookie set by a right answer still
  takes effect on the next load (code-only, inferred from the cookie flow).

## 9. Business Rules

- **One secret per server.** The owner's password, checked against an Argon2 verifier
  (`cloud/mod.rs:235-239`; ARCHITECTURE.md:226). No usernames, no accounts.
- **Two-step code:** IF the server has a `totp` secret THEN the 6-digit code is checked against the current
  30 s window or the one before or after (`auth.rs:84-86`), ELSE the code is ignored, whatever was
  typed (`cloud/mod.rs:239`, `is_none_or`). The page can't tell which case applies and always
  shows the field (`mod.rs:1015`).
- **Wrong-try limit** (`auth.rs:127-158`), per address:
  - after 5 wrong tries, each further try waits `2^(n−5)` s: 1, 2, 4, … up to 900 s (15 min);
  - the wait counts from the last try;
  - a right login clears the count;
  - entries older than an hour are dropped once the table passes 10,000 addresses.
- **Slow refusal:** every wrong answer takes at least 800 ms (`cloud/mod.rs:242`).
- **The same message for password and code:** the server answers "wrong password or code" for
  either (`cloud/mod.rs:243`), so the page can't say which one was wrong.
- **Session:**
  - a random token is kept hashed on the server for 30 days, and expired ones are swept at each
    login (`cloud/mod.rs:245-257`);
  - the cookie is `hc_session`, `HttpOnly; SameSite=Strict; Max-Age=2592000`, `Secure` on HTTPS
    (`:258`);
  - Log out deletes the token and clears the cookie (`:262-267`);
  - there is no "this device only" or shorter option.
- **Watching from outside is owner-only:** without the cookie, `/api/me` says `owner:false` and the
  page asks to log in (`mod.rs:289-291`). On the home Wi-Fi, watching needs no login (`lan.rs:33`).

## 10. Permission Rules

| Who | Sees the login | Can get past it |
|---|---|---|
| Anyone outside, no cookie | yes, the whole page | only with the owner password (and code) |
| Owner with a valid cookie | no | already in |
| Anyone on the home Wi-Fi (agent's page) | no; a quiet "Owner log in" in the top bar opens the panel | watching needs nothing; owner actions need the password (`lan.rs:288`) |

Nothing on the login screen is hidden or disabled by role; the screen exists only for the logged-out
state. The Code field is shown to everyone outside, whether or not the server uses it.

## 11. Validation Rules

| Input | Required | Default | Client check | Server check |
|---|---|---|---|---|
| Owner password | not marked (`novalidate`, no `required`) | empty | none; an empty password is sent (observed) | Argon2 verify; an empty one counts as a wrong try (`auth.rs:146-153`) |
| Code | no | empty | none; `inputmode=numeric` only opens the number pad; no length limit | only when two-step is on: 6 digits, ±30 s |

- Text is sent as typed: no trimming (`mod.rs:961`).
- The field's `type=password` hides the text. There is no way to reveal it (`Absent`, searched
  `mod.rs:926-1029`).

## 12. Error & Recovery

| Failure | Message (verbatim) | Carries | What the person still can't determine |
|---|---|---|---|
| Wrong password or code (outside) | "⚠ That password or code didn't work. After 5 wrong tries, wait a few minutes before trying again." (`mod.rs:980`) [S:out-wrong-mobile] | problem, a warning about the limit | which of the two was wrong; how many tries are left; whether two-step is on |
| Empty submit | the same message (observed) | as above | that the password was empty (nothing marks it before sending) |
| Too many tries | "⚠ Too many wrong tries. Wait 1 s, then try again." (observed after try 6; `mod.rs:974`) | problem, recovery (the wait) | that each further wrong try doubles the wait; why "a few minutes" became "1 s" |
| Right after a wait | the wrong-password message again on a wrong try (observed, try 7) | | |
| Server error with a body | "⚠ Couldn't log in: <the body, first letter lowercased>. Try again." (`mod.rs:975-976, 196-207`) | problem, recovery | what the body means, if it is technical |
| Server error with no body | "⚠ Couldn't log in: hTTP 500. Try again." (`util.rs:150` gives "HTTP 500"; `reason` lowercases the first letter; code-only) | | anything |
| Network failure mid-login | "⚠ Couldn't log in: <the browser's fetch error>. Try again." (code-only) | | whether the problem is their internet or the server |
| Server unreachable on arrival | banner "Can't reach homecam right now. Trying again…" / "Check your internet. This page updates by itself." (no form) (`mod.rs:897-898`) | problem, cause guess, recovery (automatic) | |
| Log out fails | danger banner "⚠ Couldn't log out: <reason>. Try again." (`mod.rs:435`, code-only) | | whether they are still logged in (they are) |
| Forgotten password | nothing on the page | none | that the owner resets it on the server with `homecamd-server password` (`homecamd-server.rs:19`) |

- **Home Wi-Fi panel, for comparison:**
  - a wrong password gives "⚠ That password didn't work. After 5 wrong tries, wait a few minutes
    before trying again." (`mod.rs:978`; observed);
  - during the agent's own wait, a right password is also answered "wrong password", because
    `login` returns `None` when `wait > 0` (`lan.rs:296-305, 276`, code-only). So that panel never
    shows the wait message;
  - after 7 wrong tries it still showed the same text (observed).

## 13. Accessibility

- **Headings and title:**
  - the page has no `h1`; the panel's heading is an `h2` (`mod.rs:1007`). The overview's `h1`
    renders only after loading with several homes (`mod.rs:374-376`);
  - the title is "homecam" (`index.html:7`).
- **Focus:**
  - on arrival, focus stays on the body (observed). The tab order is "homecam" link → password →
    code → "Log in" (observed);
  - after a wrong try, focus goes to the empty password (`mod.rs:983-985`; observed);
  - after success it stays on the body (observed). After Log out it is on the body too (observed).
    The home Wi-Fi panel focuses the password on opening and moves focus to the page title on
    success (`mod.rs:937-943, 352`).
- **Announcements:**
  - the error line is `role=alert`, so each new text is read out;
  - success outside is not announced (the polite region stayed empty, observed). Home Wi-Fi
    success says "Logged in as the owner." (`mod.rs:351`);
  - Log out says "Logged out." (`mod.rs:433`; observed).
- **Fields:**
  - each input has a `<label for>`;
  - the password is described by the error line and the code by its hint (`mod.rs:1011, 1017`);
  - `aria-busy` is on the button while busy.
- **Targets:** inputs and the button are 44 px tall on a phone (observed); the labels are 23 px
  (not targets).
- **Contrast:** light and dark use the SYSTEM.md tokens (labels `--text`, hint `--text-muted`,
  error `--danger`) [S:out-mobile, out-mobile-dark]. Not measured here.
- **Password managers:** `autocomplete=current-password` and `one-time-code` are set; there is no
  username field (`mod.rs:1011, 1017`).

## 14. Responsive

- One layout: a block of fields in a card that is at most 28rem wide.
  - Phone 390: the card fills the width, and inputs are 326 px (observed).
  - Desktop 1280: a 448 px card at the left edge of the 992 px column, with an empty right side and
    below [S:out-desktop].
- `--tap` is 44 px on coarse pointers and 36 px on fine ones (`style.css:15, 20`). The desktop
  inputs measured 36 px [S:out-desktop].
- No breakpoint changes the order or the content. At 320 px nothing overflows (the card is fluid,
  inferred from the CSS, `style.css:105, 125`; not run).
- Locale: English only. No dates or numbers on the screen except the wait in seconds ("Wait 1 s").

## 15. Microcopy

| Where | Text | Source |
|---|---|---|
| Heading | "Owner log in" | `mod.rs:1007` |
| Line (outside) | "Log in to watch your home from anywhere." | `mod.rs:1008` |
| Line (home Wi-Fi panel) | "The owner can approve new cameras and choose where video is kept." | `mod.rs:1008` |
| Labels | "Owner password", "Code" | `mod.rs:1010, 1016` |
| Code hint | "Only if two-step login is on." | `mod.rs:1019` |
| Button | "Log in" / "Logging in…" | `mod.rs:1024` |
| Wrong (outside) | "⚠ That password or code didn't work. After 5 wrong tries, wait a few minutes before trying again." | `mod.rs:980` |
| Wrong (home Wi-Fi) | "⚠ That password didn't work. After 5 wrong tries, wait a few minutes before trying again." | `mod.rs:978` |
| Wait | "⚠ Too many wrong tries. Wait <n> s, then try again." | `mod.rs:974` |
| Other | "⚠ Couldn't log in: <reason>. Try again." | `mod.rs:976` |
| After Log out | "Logged out." (screen reader only) | `mod.rs:433` |

- The words follow SYSTEM.md: the verb on the button, the "-ing…" form while busy, and ⚠ and plain
  words for errors.
- "Two-step login" is used only in the hint. The server's own word is "totp" or "second factor"
  (`homecamd-server.rs:20`).

## 16. Analytics

None. No analytics calls exist in the traced code (searched `mod.rs`, `util.rs`, `main.rs`). The
server logs nothing per login try beyond the in-memory limiter (`cloud/mod.rs:229-260`).

## 17. Decisions Already Embodied

| Decision | Rationale | Source |
|---|---|---|
| One owner password per home; no user accounts | Keep it simple for one family | Inferred from ARCHITECTURE.md (tiers, "owner password") |
| Outside watching needs the owner login; home Wi-Fi watching doesn't | The home network counts as trusted | Confirmed, ARCHITECTURE.md:225; QA-SPECS C12 |
| A 30-day session with no shorter option | Unknown | `cloud/mod.rs:246` |
| The same message for a wrong password and a wrong code | Not telling a guesser which part was right | Inferred from the server's one message (`cloud/mod.rs:243`) |
| The Code field is always shown outside | The page can't know whether two-step is on without asking | Inferred (`/api/me` has no such field, `cloud/mod.rs:269-276`) |
| An 800 ms delay and a doubling wait after 5 wrong tries | Slowing down guessing | Confirmed, code comment (`cloud/mod.rs:242`, `auth.rs:127-128`); QA-SPECS C9, E3 |
| The same component for the outside screen and the home Wi-Fi panel | Unknown (one code path) | `mod.rs:926-929` |
| Password resets happen on the server's command line | Unknown | `homecamd-server.rs:19` |

## 18. Observed Friction

```
F-001  The Code field and its hint "Only if two-step login is on." show for every login, and the
       server ignores the code when two-step is off.
       -> The person can't tell from the page whether their home uses a code, so whether the
          field matters for them.
       -> mod.rs:1015-1020; cloud/mod.rs:239 (is_none_or); observed login with an empty code.
       -> Category: comprehension.  Origin: model.

F-002  The wrong-password message says "After 5 wrong tries, wait a few minutes". The server's
       first wait after 5 wrong tries is 1 s, doubling with each further wrong try up to 15 min,
       and the wait message then says "Wait 1 s".
       -> The person can't predict the wait from the message, and the two messages disagree.
       -> mod.rs:978-980, 974; auth.rs:139-141; observed tries 1-7.
       -> Category: consistency.  Origin: presentation.

F-003  An empty password is sent and answered with "That password or code didn't work", and it
       counts toward the limit.
       -> The person can't tell that the field was empty rather than wrong.
       -> mod.rs:944-962 (no check); observed "empty submit".
       -> Category: error-handling.  Origin: presentation.

F-004  One message covers a wrong password and a wrong code; after it, the password is cleared and
       the code is kept.
       -> With two-step on, the person can't tell which to retype, and a stale code stays in its
          field while it expires.
       -> cloud/mod.rs:243; mod.rs:982-986 (code-only for two-step).
       -> Category: error-handling.  Origin: model.

F-005  On arrival nothing has focus; on success nothing is announced and focus stays on the body;
       after Log out focus is on the body. The home Wi-Fi panel does all three.
       -> A keyboard or screen-reader user starts at the top of an empty page and isn't told
          they are in.
       -> mod.rs:937-943 (lan only), 369 vs 343-353; observed.
       -> Category: accessibility.  Origin: presentation.

F-006  The page has no h1 and its title is "homecam" throughout the login.
       -> A screen-reader user moving by headings finds only "Owner log in" (h2); tabs don't say
          a login is waiting.
       -> mod.rs:1007, 374-376; index.html:7; observed title.
       -> Category: accessibility.  Origin: presentation.

F-007  Nothing on the screen names the home, the server, or what is behind the door; the top bar
       shows only "homecam".
       -> The person can't confirm they reached their own homecam rather than another server
          running the same software.
       -> mod.rs:368-388; [S:out-mobile].
       -> Category: trust.  Origin: presentation.

F-008  "Owner log in" is the only way in from outside; there is no viewer login and no word for
       family members.
       -> A family member can't tell whether they are meant to log in here, or that watching
          needs no login on the home Wi-Fi.
       -> mod.rs:289-291; lan.rs:33; README.md:60.
       -> Category: information-architecture.  Origin: model.

F-009  The page offers no route for a forgotten password; resetting it is a server command.
       -> The person can't learn from the page what to do, or that only the server's admin can
          reset it.
       -> homecamd-server.rs:19; Absent in mod.rs:926-1029.
       -> Category: error-handling.  Origin: model.

F-010  Network and server failures show the raw reason: the browser's fetch error, or "hTTP 500"
       (the first letter lowercased).
       -> The person can't tell whether their internet or the server failed.
       -> mod.rs:975-976, 196-207; util.rs:147-151 (code-only).
       -> Category: error-handling.  Origin: presentation.

F-011  On the home Wi-Fi panel, a right password during the agent's wait is answered "That
       password didn't work", and the wait is never shown.
       -> The owner can't tell that waiting would let the right password through.
       -> lan.rs:296-305, 276; mod.rs:978 (code-only; 7 wrong tries observed with the same text).
       -> Category: error-handling.  Origin: model.

F-012  A login that ends while a camera is open replaces the page and changes the address to
       /watch; a fresh load of a camera address keeps it and opens that camera after login.
       -> After logging in again mid-visit, the person lands on the overview, not on the camera
          they were watching.
       -> mod.rs:556-563 (code-only); observed fresh load on #camera.
       -> Category: navigation.  Origin: model.

F-013  On desktop the card sits at the left of an otherwise empty page.
       -> The eye lands on the top-left corner. Nothing else competes, but the page reads as
          unfinished.
       -> [S:out-desktop]; style.css:125.
       -> Category: cognitive-load.  Origin: presentation.

F-014  Busy keeps both fields editable while "Logging in…" is disabled.
       -> Edits typed during the 0.8-1 s wait are not what was sent; the person can't tell.
       -> mod.rs:1011-1018 (no disabled), 1024; observed busy.
       -> Category: feedback.  Origin: presentation.
```

## 19. Open Questions

1. Is two-step login on for the real server? `Outside this codebase` (the server's store).
2. Who in the family knows the owner password, and do they log in from outside? `Unknown`.
3. How often does the 30-day session run out for the owner, and how often do they log out on
   purpose? `Unknown` (no analytics).
4. Do people reach the outside page from a bookmark, a home-screen icon, or a link the app or
   start page gives them? `Unknown`. The start page (05-start) has a "Watch" path on the home
   network only (README.md:60).
5. Is the left-aligned desktop card intended (shared with the home Wi-Fi panel), or legacy?
   `Unknown`.

## 20. Assumptions

- The test server matches the real one for the login (same build, two-step off). Unverified for
  the real server; it can't be checked without logging into it (the brief forbids touching it).
- "Owner" means the person who installed homecam, as in README.md and ARCHITECTURE.md.
- The brief says not to ask the user during design rounds. The boundary was taken as the outside
  login screen; the home Wi-Fi panel stays with 01-home and is cited here only for comparison.

## 21. UX Acceptance Criteria (current behaviour)

- **Given** a browser with no `hc_session` cookie, **when** it opens the server's `/watch`, **then**
  `main` shows only the "Owner log in" panel with "Owner password", "Code", the hint and "Log in",
  and the top bar shows only "homecam".
- **Given** the panel, **when** the page has loaded, **then** focus is not in the password field.
- **Given** an empty password, **when** "Log in" is pressed, **then** the request is sent and the
  answer is "⚠ That password or code didn't work. After 5 wrong tries, wait a few minutes before
  trying again."
- **Given** a wrong password, **when** submitted, **then** the button reads "Logging in…" (disabled)
  for at least 0.8 s, then the error shows, the password field is empty and focused with
  `aria-invalid="true"`, and the code keeps its text.
- **Given** 5 wrong tries from one address, **when** a 6th try comes within 1 s of the 5th,
  **then** the error reads "⚠ Too many wrong tries. Wait 1 s, then try again." and the password
  is kept.
- **Given** two-step off on the server, **when** the right password is sent with any code (even
  empty), **then** the login succeeds.
- **Given** the right password, **when** submitted, **then** the server sets `hc_session`
  (HttpOnly, SameSite=Strict, 30 days), the panel goes, and the home overview, or the camera the
  address names, loads, with no announcement.
- **Given** the owner logged in outside, **when** "Log out" is pressed, **then** "Logged out." is
  announced, the panel returns, and the homes are cleared.
- **Given** a camera view open outside, **when** the login ends and the page reconnects, **then**
  the panel replaces the page and the address becomes `/watch`.
- **Given** the home Wi-Fi page, **when** the agent's wait is running and the right password is
  sent, **then** the panel shows "⚠ That password didn't work. …" (code-only).
