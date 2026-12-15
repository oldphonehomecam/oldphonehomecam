# Login: words, objects, roles

## 1. Where it sits

```
/watch, outside (the server's page)
├─ not known yet ─────────► skeleton (or the can't-reach banner)
├─ not logged in ─────────► LOGIN
│     step 1: password
│     step 2: code (only when two-step login is on)
│     └─ right ───────────► the screen the address names
│                             (home overview · camera · day · settings)
└─ logged in ─────────────► that screen
      └─ Log out / login ends ─► LOGIN (with a notice)
```

The login has no address of its own: it takes the place of whatever `/watch…` asked for, and gives
the place back after logging in. The home Wi-Fi panel (01-home §7) is a different thing: a small
form over a page that already works, for owner jobs only.

## 2. Words

New words for this page follow SYSTEM §11.

| Use | Not | Where |
|---|---|---|
| Log in (button, h1) | Sign in, Login (as a verb) | h1, button |
| owner password | password (alone in a label), admin password | label, errors |
| the 6-digit code | TOTP, OTP, second factor, 2FA | code step |
| authenticator app | TOTP app | code step |
| two-step login | 2FA, MFA | only in decisions and help, not needed on the page |
| server | cloud | errors, forgot line |
| home Wi-Fi | LAN | footer |
| Your login has ended | session expired, token | notice |
| You stay logged in on this device | session, cookie | session line |

The h1 is "Log in", not "Owner log in". Who logs in is told by the label "Owner password". The page
doesn't need to say "owner" twice, and a family member with the password reads "Log in" as being
for them (decisions.md, the answer to the spec's open question 2).

## 3. Objects

| Object | What the person sees | Truth behind it |
|---|---|---|
| The login | "Log in", 30 days on this device | a cookie the page can't read; the server keeps its hash |
| The wrong-try count | "2 more wrong tries…", "try again in 8 s" | per address on the server (and on the home computer for the home Wi-Fi panel); a right login clears it |
| The code | "the 6-digit code from your authenticator app" | a 30 s code from the secret the owner added with the server's setup |
| The host | "on homecam.example.com" | the page's own address |

## 4. Roles

| Who | Sees | Gets |
|---|---|---|
| Anyone outside, not logged in | the login | nothing else; the footer says the home Wi-Fi needs no login |
| Owner (or family with the password) | the login, then everything | the full app for 30 days on this device |
| Anyone on the home Wi-Fi | never this page | watching without login; the owner panel (01-home) for owner jobs |

Nothing is hidden or disabled by role on the login itself.

## 5. Progressive disclosure

| Level | Shown | How |
|---|---|---|
| L1 | password field, Log in | always |
| L2 | Show, the error, the wait | Show always; messages on need |
| L2 | the code step | only when the server asks |
| L3 | session line, home Wi-Fi line, host | always, muted |
| L4 | "Forgot the password?" line | a quiet fold, closed by default |
