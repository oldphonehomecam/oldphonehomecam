# 10. The redesign of December 2026: viewer, settings, camera page

Released 2026-12-27. Where this file and 01, 02, 04 or 09 differ, this file is the page. It came from
reading every case of the three pages as they were, four critiques (hierarchy, effort, edges, a
newcomer), two more rounds of them, and four looks judged side by side.

One page whose top changes, over one kind of day. All of it is done in the pages, except what is
marked **app** (the next Android version) and what §11 lists.

## 0. Settled (don't reopen)

Videos in threes by hour · cameras in a fixed order, by name · the word "offline", never "Online" · "All 5 cameras are on" (never "all good") ·
no bell: a sentence that opens **Things to check** · recap line on home until opened on this device · leaving a running browser camera is told
afterwards, not asked · "Add it" / "Not mine" in the notice · another day ends live · "the cloud" is the one word · no button to plans.

## 1. Rules

- **T1 One day, one form:** day strip → (recap) → cameras → hours → videos.
- **T2 One screen, one time:** what stands above belongs to the day below.
- **T3** Day, hour and camera are independent: changing one keeps the others.
- **T4 Newest first** everywhere. "Later" is newer, "Earlier" older. Only the film runs forward.
- **T5** Home's list never ends at midnight: under 6 videos today, "Yesterday" follows until 6 are shown, then "All of yesterday ›".
- **T6 The list picks.** Up to 12 videos in the day: all, no hour headings. More: each hour shows 3 (each camera's best first, by worth, drawn newest first) and "4 more".
  **Today's newest 6 are always shown, whatever their hour or worth.** An hour reached from the bar, or opened, is whole (60 at a time).
- **T7 What is drawn doesn't move.** A new video goes in by itself only while the page is at its top and untouched for 10 s; else "1 new video" stands at the start of the list. What was deleted goes.
- **M1** One fact, explained in one place; elsewhere only its short form, which leads there.
- **M2** Say only what was seen, and since when. *Not known* is a state: a grey ring. A field that is missing makes no sentence. Reasons come from a closed list, else "Something went wrong. Try again."
- **M3** Only exceptions speak.
- **M4** A filled red dot means live or recording now, nothing else. Trouble: the crossed circle, in the danger color, not filled. To do: a triangle, amber.
- **R4 Back.** One step more for: a camera or video opened, a day opened from home, settings, one camera's settings, Things to check, Add a camera, the owner log-in, full screen **and every question**. Back, Escape, ✕, a tap beside (sheets and windows only; it presses nothing) take away the topmost; on a question they mean no. No step for: day to day, hour, chip, Earlier/Later, folds, a saved choice.
- **R5 A choice saves itself.**
  1. The control shows the new choice at once. One request at a time per camera or home; later changes wait and go as one, built on the newest settings read, touching only the fields changed.
  2. "Saved" shows after the list was read again and has the new value. If it comes back different: "The home computer didn't keep this. It may need an update." (a cloud home has no home computer: "This wasn't kept. Try again.")
  3. Beside it: "Saving…" → "✓ Saved · Undo". After 15 s: "No answer yet. [Try again]". Failed: the old value returns, with the reason. Connection lost while saving: "Not known if it was saved", and the list decides on return; the old value doesn't come back by itself. Offline camera: "✓ Saved. Bedroom gets it when it's back."
  4. Leaving the page sends what waits. If that fails, an arrival note: "Kitchen's quality wasn't saved. [Open]".
  5. Not connected, home offline, read-only: choices are off, one reason on top; everything can be read.
  6. A stored value outside the list is its own choice: "900p (now)".
  7. Only answers that belong together (password, a camera's login, a new code) have a button.
- **R6** Undo what can be undone. **Ask once**, saying what goes and since when, before what deletes video or cuts something off. After such a question no Undo: "Saved. Older video is being deleted." Logging out never asks.
- **R7** A filter is never remembered between visits. A page hidden for over 30 min on Today opens as the new Today.
- **P1 Every address ends in content**, its shapes, the login, or a panel with a way out. An ended login replaces whatever is open and comes back to the same address. A settings link without the owner's login shows the log-in panel in its place. "/" and `/camera` at home, home computer not answering: the strip's words, never the cloud's start page.
- **A1** Targets 44 px. Sticky parts ≤ 40% of the visible height (`svh`); else the least important lets go first. Buttons wrap. 320 px works.
- **A2 Large text is measured:** the page measures a hidden line; from 1.3× `data-text="large"` on the root (threes become twos), from 1.8× `"huge"` (one).
- **A3** Every change of screen sets the title ("Tuesday 22 December · Old Phone Home Cam") and focus on the h1. Focus never falls to nothing: after delete the next video; after Earlier/Later it stays; after a question where it was opened; a question starts on "Keep it". Said once, politely: live started/stopped, "Playing 12:56, Living room", a new day with its count, saved, deleted, failed, a camera going offline while it's open.
- **K Keyboard**, no text field focused: Space plays, ←/→ 10 s, Shift+←/→ earlier/later, F full screen, Escape as R4. Strip, chips and hours are one Tab stop each.

## 2. Home

Header, one bar (56 px): app icon (spoken "Old Phone Home Cam, to the top"), **h1 the home's name**, right: gear "Settings" (owner) or "Owner log in" (at home, without it). Several homes: h1 "Your cameras".

**Strip**, on every page under the header, only for this page's own connection: "Connection lost. Reconnecting…" · outside: "Can't connect right now. Check your internet. [Try now]" · at home: "The home computer isn't answering. Check that it's on and connected to the Wi-Fi. [Try now]" · back: "Connected again." for 3 s. "Checking…" becomes one of these after 10 s. Never checked before: "Not known right now", without a time.

**The sentence** (≥ 44 px). First match:

| State | Icon | Words |
|---|---|---|
| opening | ring | "Checking…" |
| not connected | ring | "Not known right now · last checked 14:02" (tiles then show no "Recording", "Offline", "Joining…") |
| plan ended (outside, owner) | triangle | "Your plan ended. Videos in the cloud stay until 14 Jan" (in the app: "This account is paused. Videos in the cloud stay until 14 Jan"); no camera then counts as offline |
| home computer offline (health, or `/api/homes`: has_agent and not agent_connected) | crossed | "The home computer has been offline since 09:12" (+ " · 2 cameras still work"); its cameras aren't problems of their own |
| nothing kept (no cloud and no home computer keeps the video of a camera in use) | crossed | "No video is being kept" (one camera only: "Nothing from Hall is being kept") |
| 1 / 2 / 3+ offline | crossed | "Bedroom has been offline since 10:24" ("since Fri 25 Dec"; never connected: "Garage hasn't connected yet") / "Bedroom and Garage are offline" / "3 cameras are offline" |
| connected, takes pictures, no video open now, and neither a picture nor the end of a video for 10 min or 5 × its interval, the longer | triangle | "No picture from Hall for 40 min" |
| viewing used up | triangle | "This month's viewing is used up. Pictures and videos are back on 1 Jan" |
| no owner password (at home) | triangle | "Anyone on this Wi-Fi can add a camera" |
| the other problems | triangle | their headline |
| fine | check | "All 5 cameras are on" (one: "Hall is on"; at home in a home that also has cloud cameras: "3 cameras are on") |

Crossed always comes before a triangle, except plan ended. Several: the first, then " · and 2 more". It opens Things to check. When fine, a second target beside it: "**Last movement 12:56 ›**" opens that video (from the lists read, never from Health; another day: with its date; unknown: left out).

**Request** (owner; one box at a time, "1 more" is said): "**Nursery** wants to join. Only add a camera you just set up." [Add it] [Not mine → asks]. Not possible now: no buttons, "You can add it when the home is back." (plan ended: "This account can't add cameras now"). Then the computer's request and the place question, same box.
**Arrival note:** "Kitchen was removed." · "Kitchen is in Beach house now." · "That camera isn't in this home any more." · "The camera on this device is off. You left its page. [Start it again]" · [OK].

**h2 Now** + tiles. The newest picture, the name on it at the bottom left (white on ≥ 65% shade; one line, whole when spoken). Only exceptions on it: "● Recording", crossed icon + "Offline" (grey picture), "Joining…", "12 min ago" when older than 10 min. No ▶. Tap = live.
Columns: 1 camera 1; 2–4 cameras 2; 5+ 3; `large` 2, `huge` 1; under 22.5rem one fewer (not under 1). From 40rem as many of 13rem as fit; under 30rem of height as many of 9rem.
Owner: "+ Add a camera" in the free cell of the last row, else as a line below. Put away: "1 camera put away ▾" below, quiet.
**Recap line** (a server made one; not opened here yet): collage, "Yesterday in 44 seconds" ▶: opens yesterday with the film playing. Without film "Yesterday, 123 videos ›". One that comes late waits for the next opening.
**h2 Today** + "38 videos" · day strip · hours · videos (§3), all cameras.

**Several homes:** under the header one sentence per home, each opening its own Things to check. Then per home: h2 name ("It's 23:10 there" when its clock differs), request, tiles, recap line, its newest 3 videos, its own day strip (any day, Today too, opens that home's day page).
**Desktop ≥ 60rem:** left 3/5 now, right 2/5 today.
**Empty:** see §8; a camera and no video yet: "Hall is watching. Walk past it to try: it keeps a video when something moves." (only while it's connected, else its offline words).

## 3. A day

- **Strip:** "Pick a date" (calendar, fixed at the left), then days that scroll, today at the right: the last 14, or the 7 around an older one and Today. Weekday over number.
- **Recap** (finished day, where the cloud made one), under the strip: a card of 106 px (film's picture 160 × 90 with ▶, "The day in 44 seconds"), the moments as one row to swipe, one line for who was off ("Bedroom was off 3 h in all ▾"; not for a camera that keeps no pictures between videos). A tap opens the film's stage under the header, in place of the card, as in §4: line 1 "The day in 44 seconds", line 2 [Save] [Share]. Closing it brings the card back; Back does the same (one step). With one camera chosen the film and the moments go; its own off line stays: "Bedroom was off 02:10–05:40." Without a recap, nothing is said.
- **Cameras** (not on home; not with one camera): "All 123 · Front door 45 · …". One chosen: the h2 reads "Tuesday · Garden".
- **Hours:** 24 bars, one slider ("18:00 · 4 videos"); slide or tap, on lift the list goes there, that hour whole; an empty one goes to the nearest and says so. Hatched: an offline camera since it was last connected; on a finished day the recap's gaps. For All: only hours when every camera was off. From 6 videos on.
- **Videos:** picture around what moved; on it only "▶ 0:14", "● Recording" or "End missing"; under it **12:56**, the camera (when all are shown), what was recognised ("Person, pet").
- **States:** loading: shapes. A camera's list failed: "The videos of Garden didn't load. [Try again]". Offline today: "Nothing from Bedroom since 10:24: it's offline." Viewing used up: no picture boxes, a plain list; tiles say "No picture until 1 Jan"; the recap line has no ▶. Home computer offline: one line for all: "Nothing from the home computer since 09:12. Phones and laptops send theirs later." Nothing: "No videos yet today" / "No videos from Garden on Tue 22 Dec [All cameras]". Never "quiet", never "nothing moved" as a fact.
- Kept fresh: the whole day once, then every 20 s only from the newest known, less 10 min.

**The day page** (`#recap=<day>&home=<home>[&only=<camera>]`): header "‹ Home", h1 the day ("Yesterday", "Tuesday 22 December"), strip, recap, chips, hours, videos. From home it adds one step; from day to day none; *Today* goes home (several homes: that home's Today).
Desktop without a recap: the list takes the full width.

## 4. A camera, or a video opened

Header "‹ <Home | Tue 22 Dec>", h1 the camera's name (several homes: the home under it), gear "<name> settings" (owner).

**Stage** 16:9, edge to edge on a phone, sticks with line 1.
**Line 1** (44 px): live: "● Live". A video: "**12:56** · 0:14 · Person", then [‹ Earlier] [Later ›].
**Line 2** (scrolls away): live: [Talk] (owner, it has a speaker, not in the app). A video: [Save] [Share] [Delete] (owner; quiet, apart) … [Watch live] (no dot; only when live is possible and it isn't on). Recording: "You can save it when it's done." End missing: "The end is missing, so it can't be saved."
**On the picture:** full screen always; "Stop watching" after a tap or on focus.

- **A chip opens that camera:** title, stage and list change, day and hour stay. Today: live. Another day: its newest video, still, with ▶. ***All*** changes only the list. From a tile its camera is chosen; from a video in all cameras, *All*.
- **Earlier/Later** go through every video of the day in the chosen cameras, also those behind "4 more"; at the ends the button is off. The hour gone to opens.
- **Another day:** live ends; that day's newest video, still, ▶.
- **End of a video:** stays on its last picture with ▶.
- **Offline, no live, …** is said on the stage, once: what · since when · what still works · what to do . Row 10 ends: "A phone or laptop goes on recording by itself and sends the videos later." Never tried when it can't come (plan, viewing used up).
- **Delete:** "Delete this video everywhere? It can't be undone." [Keep it] [Delete], in line 2's place.
- A link to a deleted video: "This video is gone. It was deleted."
- **Save** uses the pieces already here. "Look in your downloads."
- Address `#camera=<c>[&day=<d>][&video=<v>][&all]`. A link to a video shows it still, with ▶; a tapped one plays.

On its side: the stage fills the height. Desktop: stage and lines left, day right.

## 4b. Login

h1 "Log in". One line says what for: "To see Saturday 26 December." / "To see this camera." / "To see your cameras." / ended: "Your login ended. Log in again." Field "Password", hint "The one chosen when the cameras were set up. If that wasn't you, ask the person who did." At home the panel stays "Owner log in".

**No plan:** h1 "Watch on your home Wi-Fi". "This account keeps nothing in the cloud. At home, open the home computer's page; watching there is free." Then Settings. The same in the app. No button to plans. Plan ended and no camera: "No cameras. This account can't add any now."

## 5. Things to check

The drawer, h2 "Things to check". Each problem: icon, headline, detail, what to do; a camera's row opens the camera (its step replaces the sheet's), "Videos kept" opens settings (owner). Nothing: "Nothing to check." "Technical details ▾" as today, without anything about our server's disk; "Still sending older videos to the cloud" without a number.

## 6. Settings

One list with lines. Order = how often, distance = how bad. ▾ opens in place, › leads away.

1. **Cameras:** picture, name, only an exception in words. "+ Add a camera".
2. **Videos:** *How long they're kept* ▾ · at home: "355.8 GB free, videos back to 27 Nov", "Open the video folder" · cloud: *Space* and *Watched from outside this month*, each with its bar.
3. **Times and email:** Daily recap by email (switch, with the address) · 12-hour clock (switch) · Time zone ("Tokyo time, now 13:24") ▾.
4. **Account:** email (and the plan's name, not in the app) · Password ▾ · Log out other devices · Log out.
5. **Rarely needed ▾:** the home's name · home computer(s) · download my data · delete this home · delete my account · privacy, terms.

At home: Cameras, Videos, Home computers, Log out. Several homes: each home's cameras and videos under its name.

**A camera's settings** (address as now): picture, Name (saved on Done or leaving; empty: the old one returns) · **Quality** three buttons · **Say what moves** (switch, where the home computer can) · **If the picture is turned** ▾ · *Its videos:* where they're kept ▾ (not for a camera in `movable`), your voice there ▾ · **More ▾:** pictures a second (5 10 15 30), start before (0 5 10 20 30 s), go on after (5 10 20 30 s), between videos a picture every (10 s, 1 min, 5 min) or none · Wi-Fi camera: address, "Change its login", its true reason · Another place ▾ · **Put away** (switch: "Keeps its videos, and isn't missed") · **Remove** → "Remove Kitchen? Its videos can't be opened any more. To keep them in view, put it away instead. They stay stored until space is needed." [Keep it] [Remove].
After Quality or Say what moves: "Use for all 5 cameras" (those that can, not put away); Undo gives each its own back.
**A home made on the web with a home computer** (`mode` hosted, `has_agent`): Videos kept and the cameras not in `movable` are shown, not changeable, from outside: "Change this at home, on the home Wi-Fi." The same for every owner's act on a camera not in `movable`, from outside: the request has no buttons ("You can add it at home, on the home Wi-Fi."), and no Talk and no test sound. The computer's request likewise.
**How long videos are kept:** a switch per place, then days as choices: 7, 30, 90, "until space runs low" (home) / "as long as possible, up to 180 days" (cloud, the plan's days; nothing above it is offered). On each camera: at most 4 8 16 32 GB; offered only with a home computer. More: at once. Fewer, or a place off: "This deletes video older than 7 days at home, back to 27 Nov." / "This deletes all video kept in the cloud." (+ "Garden and Hall record only to the cloud: all their videos go, and new ones are kept nowhere.") [Keep it] [Delete and save]. At home off, cloud on, deletes nothing the cloud lacks: "The home computer lets go of its copies once the cloud has them. The cloud keeps them up to 180 days." The last place can't be turned off: "Videos have to be kept somewhere." A camera's own places ask the same question, also when going back to "as the home" drops one.
**New code for the home computer:** with one linked, asks: "The home computer is cut off until the new code is put in there."
**Delete my account** on a paid plan: "This doesn't end a plan you pay for. End that first." (in the app: "A subscription goes on until you end it.")

## 7. The camera page (browser; the same in the app)

**Off:** h1 "Use this device as a camera", picture, name (tap: Front door, Kitchen, Living room, Bedroom, Garden), "Plug it in, and keep this page open and in front.", "People here will be filmed. Tell them.", [Start camera] at the bottom edge.
**On:** "Kitchen · for Home", then the **band**, full width, readable from 3 m. *Big word* says only what the camera does; the *second line* what's in the way:

| Big word | Look | Second line |
|---|---|---|
| **Camera on** | the yellow band, a dark eye | "It keeps a video when something moves, and a picture every minute." (its real setting) |
| **Recording** | filled live red, the eye watching | "Something is moving." |
| **Not recording** | not filled: page color, thick danger outline, crossed circle | why, and what to do: stopped, storage full, "Not in Home any more. Nobody sees its videos." [Log in and add it]; one that never was in: "Not in Home." When the cloud answers that this camera isn't approved, the page stops the camera first, then shows this. `/camera?site=…` logged out, on the cloud, asks for the login before Start. |

In the way (amber triangle; never changes the big word): "One step left: on your own phone, open Old Phone Home Cam and tap “Add it”. It records here until then." · "It can't reach the home. It keeps the videos here and sends them later." · from 2 GB: "No room left here. The oldest videos that wait are being deleted."
Then: "Someone is watching live." / "Someone is speaking to you through this device." · "Anyone on this Wi-Fi can watch. From outside, nobody without the password." (cloud: "Only people with the password can watch.") · picture · one line for battery or heat · Details ▾.
**Stop camera** pinned at the bottom, always; outlined; 24 px free under it.
Messages on the picture (camera refused, busy, none, insecure) as today. The top bar's name isn't a link while on. Leaving stops it; the next page says so.
**App:** the same band, words and order; name first, then the home found ("For Home", Start) or "Scan a code"; "Switch home" gets Cancel; back closes scan, address, switch first; stopped by Android: the same notification as after an update; a phone in a home starts only for that home; several homes found: a list "Which home?", never the first.

## 7b. Inside the app (today's 0.7 too)

Cloud: no gear in the header of home (it has a Settings tab); a camera's gear stays; no Talk; Account without the plan's name; plan words in the app's form; no "Use this device". Home Wi-Fi: as in the browser, but no Talk and no "Use this device". **app**, later: the active tab goes to its first screen; Watch at home opens inside the app when the home has a secure address.

## 8. Adding a camera

**Cloud:** "1 On the old phone, install Old Phone Home Cam from Google Play. 2 Open it, tap “I have a cloud account”, then “Scan QR code”. 3 Point it at this code." The code renews itself while the window is seen. Then "✓ Kitchen is in. Walk past it to try."
**At home:** "1 On the old phone, on this Wi-Fi, install Old Phone Home Cam from Google Play and open it. 2 Check that it says 'Found Home'. If it names another home, tap 'Enter address manually' and type 192.168.1.20:8766. 3 Give it a name and tap Start camera." (name and address filled in). "Waiting for it…" → "**Kitchen** wants to join. [Add it] [Not mine]" in the same window. "On a laptop, open <the home's https address> and choose “Use this device as a camera”." (left out without one). Quiet: "Add a Wi-Fi camera" · "Use this device instead".
Typed text: a tap beside does nothing; ✕ and back ask "Leave? What you typed is lost."
**No camera yet:** these steps are the page itself, under h1 "Make your first camera". A viewer at home: "No cameras yet. An old phone or laptop on this Wi-Fi can be one. [Use this device as a camera]".

## 9. Words

One word for one thing: Things to check · offline since · not known right now · the cloud · code · put away · End missing · Keep it · viewing · deleted. Never on screen: recap as a verb, busiest, most active, still (for a picture), seen, server, token, agent, homecam, pending, approve. "since 10:24" with *has been*; the short form "offline since 10:24" alone. Names of homes and cameras: `translate="no"`.

## 10. Taps

Measured on the released pages, by script, in a made-up home of 5 cameras (one offline):

| Goal | Before | After |
|---|---|---|
| All right? | 0 (a number) | 0 (a sentence) |
| A camera live | 1 | 1 |
| Today on 5 cameras | 9 | 0 |
| Latest video | 2–5 | 1 |
| Last Tuesday evening | 24 (5 cameras) | 2 (several homes too) |
| Save / share | 1–3 / 2 | 1 / 2 |
| Delete | 2 | 2 |
| Why offline, what to do | 1 | 1 |
| Old phone a camera, at home (app open) | 4–5 | 3 and a name (app) |
| … cloud | 6 | 5 today's app; 3 and a name with the next one |
| Quality | 5 | 3 |
| Yesterday's film | 1 | 1, then 2 |

## 11. Look

Look "d", wayfinding: yellow (`--here`) only for what is chosen, on or running; red only for live and
recording; trouble is the danger color with the crossed circle; lists are thin lines; two weights. The
camera page's band is yellow with a dark eye, red with the eye watching while it records, and outlined
in the danger color when it doesn't record. Dark mode keeps the same roles.

## 12. Not built yet

- **app:** the band, the words and the order of §7 on the Android camera screen, "Which home?",
  the tabs (§7b) and the app's plan words. The Android app is as before.
- "Open the video folder" (§6).
- The one-camera form "Nothing from Hall is being kept" (§2): it says "No video is being kept".
- Saving a camera's choice from outside, for a home made on the web whose camera records through the
  home computer, can answer "The home computer didn't keep this" although the choice reached the cloud:
  the cloud keeps it, the home computer's copy isn't updated. To look at on the cloud's side.
