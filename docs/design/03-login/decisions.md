# Login: design decisions (round 1, 2026-12-14)

Method: designer-cognitive skill, six phases. Inputs only: `ux-spec.md` (friction F-001..F-014,
open questions §19), the screenshots in `evidence/` and `shots/03-login-states`, README,
ARCHITECTURE, QA-SPECS (C8, C9, E1-E3), the shared rules in [SYSTEM.md](../SYSTEM.md) and the
home overview's owner panel (`01-home`, Blueprint §3, Interaction §7). No source code was read for
the design.

**Goal.** The owner, or a family member with the password, on a phone away from home, gets in
fast and is sure they reached their own home. Every error says what happened and what to do. The
screen works with a keyboard, a screen reader and a password manager.

**Answers to the spec's open questions** (§19), taken as the recommendations, since the owner was
not asked during the round:
- Q1, two-step on the real server: design for both cases.
- Q2, who knows the password: assume the owner may share it with family, so the words address
  "you", not "the owner".
- Q3, how often the session ends: unknown; the 30-day session stays.
- Q4, how people arrive: a bookmark or a home-screen icon, so the address bar may be hidden.
- Q5, the left-aligned desktop card: legacy, free to change.

Each round lists the questions, the recommended answer, and the answer taken (always the
recommendation, as the brief asks). The owner can overturn any of them before the build. Exact
strings in the four handoff files are the ones to build.

---

## Phase 1: audit of the screen as it is

- **Scan pattern:** a short F. The heading, one line, two fields, then the button. The eye ends at
  the top-left on desktop with nothing else on the page (F-013).
- **Mental model vs. system:** the screen is organized around the server's check: password plus
  code, one shared error. The person's model is "type my password and get in". The Code field
  makes everyone think about two-step login, even when it is off (F-001). The shared error hides
  which part was wrong (F-004).
- **UI debt:**
  - the home Wi-Fi panel (a small form inside a page) was stretched into a whole page without its
    own heading, title, focus or announcement (F-005, F-006);
  - the messages promise a wait rule that the server doesn't follow (F-002, F-011);
  - raw reasons reach the screen (F-010).
- **Trust:** nothing says whose homecam this is (F-007). Nothing says where to go if you're not
  the owner (F-008) or forgot the password (F-009).

## Phase 2: jobs

| Level | Job |
|---|---|
| L1 | Get in with the password (and the code, only if asked) |
| L2 | Know it's my homecam; see what I typed; know why it failed and when I can retry |
| L3 | How long I stay logged in on this device; that home Wi-Fi needs no login |
| L4 | Forgot the password |

## Round 1: the page

**Q1: What is this page, in words?** Today the only heading is the panel's h2 "Owner log in", and
the tab says "homecam".
**Recommended**: give it a page title, h1 "Log in", with the line under it "Watch your home from
anywhere." `document.title` "Log in · homecam". A page needs one name that matches the action,
for screen readers, tabs and history.
**Taken**: as recommended.

**Q2: How does a person know it's their homecam (F-007)?** The home's name can't show before login:
anyone could read it. The server's own address is public: it is the address bar, which a
home-screen icon hides.
**Recommended**: show the server's address under the line, muted: "on homecam.example.com" (the
page's own host). It leaks nothing and matches what the owner typed or bookmarked. The home's
name appears right after login, as the next page's title.
**Taken**: as recommended.

**Q3: Where does the panel sit?** Today it is a left card on desktop with empty space around it.
**Recommended**: one centered column, `max-width: 24rem`, top-aligned `--sp-7` under the top bar
(not centred vertically, so the phone keyboard doesn't move it). On a phone it is the full width
with no card background: the page is the form. On desktop it is a `--surface` panel. One block,
one path from top to bottom (Z-pattern not needed).
**Taken**: as recommended.

**Q4: What about family members and the home Wi-Fi (F-008)?**
**Recommended**: one muted line under the form: "At home on the home Wi-Fi? You can watch there
without logging in." It is low weight (L3) and answers "is this for me?". No link: the page can't
know the home computer's address from outside.
**Taken**: as recommended.

## Round 2: the fields

**Q5: The Code field (F-001, F-004).** It shows for everyone and is ignored when two-step login is
off. Options:
- (a) keep it, with a better hint;
- (b) put it behind "I use a code";
- (c) a second step that asks for the code only when the server needs one.

**Recommended**: (c). Step 1 asks for the password only. If the password is right and the server
has two-step on, the server answers "code needed", and step 2 asks "Enter the 6-digit code from
your authenticator app." with the password kept behind the scenes. A wrong code then says "That
code didn't work", so the person knows which part to fix. This tells a guesser that the password
was right, but the code still protects the account, and the wrong-try limit counts code tries as
well. The common two-step pattern works the same way.
**Taken**: (c). Server change: `/api/login` answers "code needed" and "wrong code" apart from
"wrong password" (Interaction §3).

**Q6: Seeing the password.** Typing a long password on a phone is error-prone.
**Recommended**: a quiet "Show" button at the right of the field ("Hide" when shown,
`aria-pressed`), at least `--tap` wide. It goes back to hidden after each try.
**Taken**: as recommended.

**Q7: Password managers.** The form has no username, so managers save the password with an empty
name or skip it.
**Recommended**: add a visually hidden, read-only username field, `autocomplete="username"`,
value "owner", out of the tab order and hidden from screen readers. Keep
`autocomplete="current-password"` and, for the code step, `one-time-code`.
**Taken**: as recommended.

**Q8: An empty password (F-003).**
**Recommended**: check it on the page: "⚠ Type the owner password." No request is sent, and the
limit is not used up. The same goes for an empty or non-6-digit code: "⚠ Type the 6-digit code."
**Taken**: as recommended.

**Q9: Focus on arrival (F-005).**
**Recommended**: focus the password field when the page shows. The field's description includes
the page line, so a screen reader still hears what the page is. On phones the browser may not
open the keyboard without a tap; that's fine.
**Taken**: as recommended.

**Q10: Caps Lock.** Wrong tries cost waits.
**Recommended**: while the password field has focus and Caps Lock is on, a hint under it says
"Caps Lock is on." (`--fs-sm` muted, polite). Keyboards only; phones never show it.
**Taken**: as recommended.

## Round 3: errors and the limit

**Q11: Wrong password (F-002).** Today it says "After 5 wrong tries, wait a few minutes", but the
first wait is 1 s and then it doubles.
**Recommended**: the server says how many tries are left before waits start. The page says:
- "⚠ That password didn't work. Check it and try again." while 3 or more are left;
- "⚠ That password didn't work. 2 more wrong tries and you'll have to wait." (then "1 more wrong
  try…").
Each message is true and needs no rule to remember.
**Taken**: as recommended.

**Q12: The wait.**
**Recommended**: when the server says wait, the error reads "⚠ Too many wrong tries. You can try
again in 8 s." and counts down once a second. The button is disabled, with that line as its
visible reason. At 0 the line becomes "You can try again now." (polite), and the button is enabled
and focused back on the field. Long waits show minutes: "in 4 min". Fields stay editable.
**Taken**: as recommended.

**Q13: Network and server failures (F-010).**
**Recommended**: never show raw text.
- No answer (network): "⚠ Couldn't reach the server. Check your internet and try again."
- A server error: "⚠ The server had a problem. Try again in a moment."
- The raw reason goes to the console.

What was typed stays.
**Taken**: as recommended.

**Q14: Forgot the password (F-009).**
**Recommended**: a quiet button "Forgot the password?" under the form opens one line: "Whoever set
up homecam can set a new owner password on the server." There is no reset by email or code (the
server has no such thing).
**Taken**: as recommended.

**Q15: The home Wi-Fi panel's wait (F-011).** During the home computer's wait, it answers "wrong
password" even to the right password.
**Recommended**: the home computer answers like the server: "too many wrong tries: wait N s"
(and tries left on a wrong password). The shared panel shows the same countdown and tries-left
lines. This changes the 01-home panel's messages to match: "That password didn't work…" stays the
first sentence.
**Taken**: as recommended.

## Round 4: before and after

**Q16: While logging in (F-014).**
**Recommended**: the button reads "Logging in…" (disabled), and the fields become read-only (not
disabled, so they keep their look and screen readers still read them). Nothing else moves.
**Taken**: as recommended.

**Q17: After a right password (F-005).**
**Recommended**: the page that follows (home overview, or the camera the address named) shows as
usual. A polite "Logged in." is announced, and focus goes to that page's h1 (`tabindex="-1"`).
**Taken**: as recommended.

**Q18: A login that ended mid-visit (F-012).**
**Recommended**:
- keep the address (camera, day, settings) when the login screen takes over, and go back there
  after logging in;
- above the h1, an info notice (SYSTEM §6 notice, info tone): "Your login has ended. Log in again
  to keep watching." This shows only when the login ended while the page was open, not on a fresh
  visit;
- after an owner's "Log out", the notice is "You logged out." instead, and focus goes to the
  password field.
**Taken**: as recommended.

**Q19: How long the login lasts.**
**Recommended**: keep 30 days with no checkbox (one less decision). A muted line under the button
says "You stay logged in on this device for 30 days." It sets the expectation and reminds people
on a shared computer to log out.
**Taken**: as recommended.

**Q20: Before the page knows (loading, can't reach).**
**Recommended**: as today, the overview skeleton while the page asks the server, with
"Connecting…" after 1 s. If the server can't be reached, show the banner and no form: a password
can't be checked then. The login shows only once the server has said "not logged in".
**Taken**: as recommended.

## Settled

All twenty decisions are taken. Changes outside the page:
- server `/api/login`: separate answers for wrong password (with tries left), code needed, wrong
  code (with tries left) and the wait;
- the home computer's owner login: the same wait and tries-left answers;
- SYSTEM.md: §17, the login page pattern.
