# UX gaps: back, navigation, and what we found on the way

2026-12-19. Explore and document only: nothing here is fixed yet.

**What was looked at:** the web app, and the Android app as it is being reworked: bottom tabs
Watch / Camera / Account, with Watch and Account in an embedded WebView (`WebPanel.kt`, not
committed yet). Some code names below (`selectTab`, `refreshLanWatch`, `FreePlanGate`, `pair.rs`)
belong to that work.

**How:**

- **Web app:** headless Chrome at phone size (412×860, touch).
  - Against a running home, read-only, and against a throwaway test home with a test owner
    password and a browser camera (Chrome's fake camera).
  - "Embedded" means the page opened as the Android app opens it: `?embedded=android` plus a fake
    `window.AndroidHomecam`.
  - Back was pressed with `history.back()`, which is what `WebView.goBack()` does.
- **Android app:** release build 0.4 on a throwaway Pixel 7 emulator (Android 16, camera
  emulated), driven over adb. It ran once with permissions granted and once without, upright and
  sideways, with its camera joined to the test home.
- Each finding says **tested** (seen running) or **from code** (read, not run).

**Priority:**

- **P0:** back loses the person's place or work, the core job is blocked, or the app breaks a
  store rule.
- **P1:** wrong or surprising often enough to notice.
- **P2:** polish, or a decision to take.

---

## The rule we're missing

SYSTEM §16 gives a **sub-screen** its own history entry (camera view, camera settings: that works).
Nothing says what back does for anything else. On Android, back should close the topmost thing
first:

1. keyboard
2. panel or modal
3. sub-screen
4. sub-state, like a QR scan or "Switch home"
5. the tab's root
6. the start tab
7. only then, leave the app

Today the web panels only answer Escape, and the Android app only knows "WebView can go back, or
leave". Most of the back gaps below come from that one hole. One rule in SYSTEM.md would close it,
with one way to build it in the web app and one on Android.

---

## P0

### 1. Back on the Camera tab always leaves the app — tested

The back handler skips everything when the Camera tab shows:

| Where | Back does | |
|---|---|---|
| Camera tab, reached from Watch | leaves the app; back to Watch was expected | tested |
| QR scan running | leaves the app; only "Cancel QR scan" stops it | tested |
| "Use a custom server" or "Enter address manually" open | leaves the app | from code |
| After "Switch home or account" | leaves the app, and there's **no cancel at all**: it resets only after a new pairing works. In cloud mode, Start disappears until the phone pairs again or the app is restarted. | from code |

### 2. Web: panels and modals aren't in history, so back skips past them — tested

Each of these closes only with Escape or its own button. Back leaves what's under it instead:

| Open | Back does | |
|---|---|---|
| Owner log in panel (`/watch`) | leaves `/watch`; in the WebView, with `/watch` as its first page, **leaves the app** | tested, browser and embedded |
| "Forgot the password?" text, opened on the Watch tab's login | **jumps to the Account tab** (see #5) | tested in the app |
| "+ Add camera" | leaves the page. On the cloud, where it shows a single-use QR with a 5:00 countdown, the code is lost. | tested on the home Wi-Fi |
| "Unsaved changes" dialog | leaves past it (see #8) | from code |
| "Remove …?" confirm, in camera settings | closes settings too, back to the camera view. Safe, but two steps at once. | tested |
| Other confirms (delete video, SYSTEM §15) | leave the screen under them | from code (Escape handlers only) |
| Details fold on the home's status | leaves the page | tested |

**Expected:** back closes the panel, modal or confirm and stays on the screen. Folds like Details
can stay out of history; they're not screens.

### 3. Someone who self-hosts can't watch in the app unless the phone is a camera — tested

- The Watch tab shows the local home only in Local mode, and that's saved only when a camera
  **starts**. Picking "Local Wi-Fi" on the Camera tab and going to Watch still shows the cloud
  login.
- So a family member who only wants to watch the home on its Wi-Fi, with no cloud account, has
  no way in. The login page even says "At home on the home Wi-Fi? You can watch there without
  logging in.", with nothing to tap.
- This is the free, open-source path, and the app hides it.

### 4. The app shows a cloud plan sales panel — from code

In the embedded Watch, `FreePlanGate` says "A Basic or Plus plan…" and has a "See Cloud plans"
button that goes to `/account`. The Account tab goes there too.

The app and its Play listing are meant never to mention the cloud plan (Play billing,
08-play-store.md). That makes this a store risk. Its words also break SYSTEM §11's plain voice:
"Tired of setting up…", and em dashes.

---

## P1

### 5. The tabs and the WebView share one back history — tested

Watch and Account are full page loads into the **same** WebView. Tested: Account → Watch, open
"Forgot the password?", back → the **Account** tab.

- Back replays tab switches, and the Camera tab isn't in that history at all. Android's rule for
  bottom tabs: back goes to the start tab, then leaves the app.
- Each switch reloads the whole web app, so a live view that was playing is gone.
- Tapping Watch again while on a camera's view does nothing, since it skips loading the same
  path. The usual tab behaviour is to go back to the tab's root.

### 6. Local Watch: the wrong home, and out to the browser — tested

`refreshLanWatch` uses the first home this Wi-Fi announced, not the home this phone joined:

- With the camera recording for the test home, Watch offered the **other** home on the network.
- With two homes, or a home typed in by hand, Watch shows a different home than the camera
  records for.
- The home announced a plain `http://…:8766` address, so Watch is only "Open local page in
  browser": the person leaves the app, its tabs and its back history. That's the normal case for
  a home installed by `install.sh`, not an edge case.

### 7. A new user meets "Owner password" everywhere, and nothing else — tested

On first launch the app opens on **Watch**, on the cloud login:

- The default tab is Watch and the default mode is Cloud; 06-android.md still says "the app's one
  screen: this phone as a camera".
- Watch, Account and the Camera tab's Cloud setup each ask for an **"Owner password"**. Nothing
  says what it is, where it comes from, or that "Local Wi-Fi" works without one.
- Someone who installed it to turn an old phone into a camera hits a wall three times.
- The two web login forms differ for the same password: Watch has the full SYSTEM §17 page (Show,
  "30 days", Forgot), Account has a small panel without them.
- "Forgot the password?" says "Whoever set up Old Phone Home Cam can set a new owner password on
  the server". That means nothing to a cloud user.

### 8. Back loses unsaved "Video kept" changes without asking — tested

| Leaving "Video kept" with changes not saved | What happens |
|---|---|
| Top bar "Old Phone Home Cam", or "Log out" | "Unsaved changes" with Stay / Leave without saving |
| Back, when it leaves the site | the browser's own "Leave site?" question (`beforeunload`) |
| Back to `/`, after reaching `/watch` from the start page | **leaves silently; the changes are gone.** Forward again shows the saved values. |

That last row is a `popstate` inside the web app, which is no unload, and the guard doesn't see
it.

Not checked: an Android tab switch. That's a `loadUrl`, and whether the WebView asks, with no
`onJsBeforeUnload`, needs the app logged in as owner.

Camera settings behave better: back with a changed name keeps the draft and marks
"Settings · Not saved" on the camera view. A reload drops it without asking.

### 9. "+ Add camera" on the home Wi-Fi doesn't say how — tested

The window says "Open this page on your spare phone while connected to the same home Wi-Fi, then
choose 'Use this device as a camera'":

- It doesn't show **this page's address**, or a QR code that opens it. The owner is looking at
  the page; the spare phone isn't.
- It doesn't mention the **Android app**, which is what the Play listing tells people to install.
- Its one big button, "Use this device as a camera", turns **the device the owner is watching on**
  into the camera. That's the wrong primary action here.

### 10. Approving a camera without seeing it — tested

- A camera waiting to join shows only a grey "New camera" box. The notice says "Only approve a
  camera you just set up", but the owner can't see what it films first. One still picture would
  let them check.
- Logged out, the waiting card says "Waiting for the owner to approve." with nothing to tap. The
  only way in is "Owner log in" at the top.
- Approve works in one tap: "✓ Added.". But for about 30 seconds, until the camera retries, the
  home reads "All good · 0 of 1 cameras online", then "… is offline". Right after approving,
  that reads like it failed.

### 11. A camera opened from a link or a reload has nothing under it — tested

`/watch#camera=…` opened straight (a reload, a shared link, later a notification) shows the
camera, but the address is **replaced**: there's no overview entry underneath. The "‹ Cameras"
button works; back leaves the app or the page. **Expected:** put the overview under it, so back
lands there.

### 12. Web camera page: back stops a running camera with no warning — from code

`/camera` → back goes to `/` inside the web app. Leaving the page closes the camera stream, so a
browser camera that is recording stops silently:

- `hc_on` stays set, so it starts again only if the person comes back to `/camera`.
- On a phone used as a browser camera, one back swipe ends the recording.

**Expected:** ask first, or keep it running and show it on `/`. Not run: it needs a browser camera
recording on a phone.

---

## P2

### 13. Coming back while recording always jumps to the Camera tab — tested

Watch → Home button → reopen lands on Camera whenever the camera runs. Someone checking the other
cameras from the camera phone loses their place.

### 14. With the keyboard up, the tab bar rides on top of it — tested

The bottom tabs sit above the keyboard, and the picture keeps about a quarter of the screen.
Typing the home address leaves the camera name field and Start off screen. The usual pattern
hides the tab bar while the keyboard is up.

### 15. Small things on the Camera tab's setup — tested

- "Enter address manually" keeps that label after the field opens; nothing closes it again.
- Only one found home shows ("Found home on this Wi-Fi"), even with two on the network; no choice.
- "Sign in & pair", "Account & homes": SYSTEM §11 writes words, not "&".
- The picture takes the top half before anything is set up. Setup sits below it and needs a
  scroll to reach Start.

### 16. First run and permissions: small gaps in a good flow — tested

The camera question is handled well:

- The picture says "needs the camera" with "Allow the camera".
- After a second refusal it says "can't use the camera", with the steps in Android's settings and
  "Open settings".

The gaps:

- Once the camera is refused for good, **"Scan QR code" does nothing at all.** No message: Android
  no longer asks, and the app doesn't say so.
- When the camera is allowed from Scan QR's own question, the scan doesn't start; it has to be
  tapped again. From code: the permission result goes on only for Start's request.
- With notifications refused:
  - The line under Stop still says "Stop it here or from the notification", right above the
    notice that notifications are off.
  - "Waiting for approval" shows twice: in the status and in a notice.
- The browser camera page still says "The owner approves it on the home's page in **homecam**".

### 17. Landscape (how a camera phone stands) — tested

It works: the picture on the left, the column on the right. Two things:

- The tab bar keeps its full height, about 14% of a sideways screen.
- Once on, the column opens scrolled past the camera's name. Nothing on screen says which camera
  this is.

### 18. Watching a past video, or changing the day: back leaves the camera — tested

Playing a past video, then back, goes to the overview, not back to live or the list. Changing the
day replaces the address, so back skips every day visited.

This may be right: a day isn't a screen. It needs a **decision**, so that it's on purpose.

### 19. The WebView's error shows the raw error — from code

The embedded page's error screen shows Android's error text ("net::ERR_…"). SYSTEM §11 wants a
plain sentence, like the native screens' "Can't reach the home computer."

### 20. Escape and back are two separate systems

The web app's panels handle Escape (`login.rs`, `settings.rs`, `view.rs`, `cam.rs`, the add-camera
modal), each in its own way. If #2 is solved with history entries, Escape and back should go
through the same close path, so they can't drift apart.

---

## Checked and fine

- **Back while recording:** the app leaves and the camera keeps recording. The notification says
  "Camera on · <name>" / "Records a video when something moves." with "Stop camera".
- **Back on the camera view and its settings (web):** goes back a screen, as SYSTEM §16 says.
- **A camera opened from a link:** the right camera, and the right day.
- **Owner login on the watch page:** a wrong password says "⚠ That password didn't work. Check it
  and try again." and keeps the panel.
- **Camera settings:** a clear form, with "Retired" offered as the gentler choice before Remove.
- **The camera permission flow,** and starting while waiting for approval: "It records here
  meanwhile".
- **The back handler switching itself off:** it looked like back would stop working after the app
  was left once. It doesn't: back that falls through finishes the activity, and the handler goes
  with it. Still fragile; worth replacing when back is redone.

## Not covered yet

- **A real phone,** and with it predictive back (Android 14+): there's no
  `enableOnBackInvokedCallback` in the manifest.
- **The cloud:**
  - QR pairing through the server.
  - The logged-in Account page, and the cloud "+ Add camera" with its 5-minute code.
  - The owner pages inside the app's WebView (for #8's tab switch).
- **Coming back from Android's settings** after allowing the camera there: revoking permissions
  from the command line confuses Android's "asked before" state, so the round trip couldn't be
  run faithfully.
