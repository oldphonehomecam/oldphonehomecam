# Android app

> The camera screen's next design (the band, its words and order) is in [10-redesign.md](10-redesign.md) §7; not built in the app yet.

The app's one screen: this phone as one of the home's cameras, recording with the screen off.
Same states and words as the camera page ([04-camera.md](04-camera.md)); follows
[SYSTEM.md](SYSTEM.md), §18 in particular. Built in code (no XML layouts) from the SYSTEM tokens
in `android/.../components/Ui.kt`; the words are in `res/values*/strings_*.xml`.

## Principles

- **Recording is never hidden** (§18): the badge on the picture, the status line, and a
  notification that stays in the main section of the shade (its own channel, default importance,
  silent) with "Stop camera". With the screen off, the notification is the sign.
- **Stop is always on screen**: right under the status line, before any notice.
- **The main action fits a phone on its side**: "Start camera" in view without scrolling on first
  run and after a stop; a phone that joined keeps its address behind "Change the home address"; a new phone finds the
  home on its Wi-Fi, and the address is typed only when it doesn't.
- **The picture shows before Start**, so the phone can be aimed.

## Layout

Turns to any side, without restarting the screen (typed text stays). Lying on its side: left (1.2 parts): the picture, black, `--r-lg`, with "Not recording" / "● On" /
"● Recording" top-left, "Someone is watching" top-right, messages in the middle, and "Switch to
front camera" / "Switch to back camera" bottom-right (off, with two cameras). Right (1 part), a
scroll column clear of the system bars. Standing: the picture on top (1 part), the column under it
(1.3 parts). What is recorded turns with the phone (its motion sensor; lying flat, with the
screen; fixed by the owner's "Picture" setting, when set), also with auto-rotate off or the screen off, so the video is upright however the phone
stands (standing gives a tall video); a side counts after 2 s; a video keeps one shape, so a turn
while one records reaches the frames when it ends; a turn is not movement (the detector starts
over):

- **Off**: h1 "Use this phone as a camera"; "For <home>" once known; the off notice (info "The
  camera is off." / "This phone isn't recording.", or danger "The camera stopped by itself." / why +
  "Start it again below."); until joined, the home this Wi-Fi announces (the agent's mDNS
  `_homecam._tcp`): "Looking for your home on this Wi-Fi…", then "Found <home> on this Wi-Fi
  (<ip>)." and Start uses it, with quiet "Enter the address yourself"; "Home address" (hint "Like
  192.168.1.10:8766. The owner finds it under Open at home.") only when asked for or when none
  answered in 8 s ("Couldn't find a home on this Wi-Fi. Type the home computer's address."); "Camera name" (hint "Where it is, like Front door. The family sees
  this name."); "Start camera" (primary); "Change the home address" (quiet, once joined); the
  server panel when needed; the battery notice (info "Android may stop the camera to save
  battery." / "In the list, choose Old Phone Home Cam, then Don't optimize (or Unrestricted), so it keeps recording." with "Open the battery list", Android's battery list: Play restricts asking directly) until allowed; tips: "Place it sideways and plug
  it in." · "Point it at what you want to watch." · "It keeps recording with the screen off. Stop it
  here or from the notification."
- **On**: h1 the camera's name; "For <home>"; the status line (the `--live` dot, headline 18 sp,
  sub line); "Stop camera" (danger-secondary); "It keeps recording with the screen off. Stop it
  here or from the notification."; the notices; a "Details" fold (Home, Videos since it started,
  Waiting to send, Picture, Power, Camera id).

## States and words

The status line, the notices and the details are the camera page's tables, with "this phone" for
"this device". The notification's title is "<headline> · <name>", its text the sub line. Also:

| When | Where | Words |
|---|---|---|
| no camera permission | picture | "Old Phone Home Cam needs the camera" / "When Android asks, choose While using the app. Only this time makes it ask again every time." [Allow the camera]; refused for good (refused, and Android no longer asks; allowed since, it counts again as never refused): "homecam can't use the camera" / "In Android's settings, open Permissions, then Camera, and choose Allow only while using the app." [Open settings] |
| looking for the home (10 s) | Start | "Looking for your home…", disabled |
| not found, new phone | panel | "Can't find your home on this Wi-Fi" / "Check the address. Or join through our server: the owner logs in there, and the video still goes only to the home." Server address, Owner password, 6-digit code ("Only if two-step login is on."), "Join through the server" ("Joining…"); "Still looking for the home on this Wi-Fi…" |
| server errors | under the button | "⚠ " + the reason as a sentence |
| notifications off, while on | warn notice | "Notifications are off for Old Phone Home Cam." / "With the screen off, the notification is the only sign that it records." [Allow notifications] (Android's page for them). Asked once, at the first Start; refused, it records without them |
| another app holds the camera (3 s) | status, notification, warn notice | "Camera paused" / "Another app is using the camera."; notice "Another app is using the camera." / "Nothing is recorded until it lets go. It starts again by itself." A camera opening (again) is not movement: the detector starts over after 1.5 s |
| stopped by itself | danger notice | started elsewhere: "This camera was started again somewhere else."; removed by the owner: "The owner removed this camera from the home. Started again, it waits for the owner to approve it." (it stops; a person starts it again); storage: "This phone couldn't save the videos (…)."; encoder: "This phone's video encoder didn't work."; "It couldn't start (…)."; updated: "It stopped when the app was updated."; restarted: "It stopped when the phone restarted."; else "Android stopped it." (the reason is kept on disk) |
| updated or restarted while on | notification (own channel "Camera stopped") | "Camera off · <name>" / "The app was updated." or "The phone restarted." + " Tap to start the camera again."; the tap starts it (Android lets a camera start only from the screen). A Force stop is a plain stop: "The camera is off.", no notification (Android says "booted" when the app opens next; the same boot count tells them apart) |
| the home can't be reached for 20 s, joined | none | it looks for the same home (site id) on this Wi-Fi and adds the address it finds to the ones it tries |

## Accessibility

- h1 and panel titles are headings; the status line is a polite live region; errors are assertive.
- "Camera on." / "Camera off." are announced; on start focus goes to the h1, on stop to "Start
  camera".
- Every button is at least 48 dp tall; labels sit above fields (`labelFor`).
