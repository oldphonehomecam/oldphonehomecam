# Camera page

> **Redesigned 2026-12-27.** Where this file and [10-redesign.md](10-redesign.md) differ, 10-redesign.md is the page.

`/camera` on the home Wi-Fi: turn this device into one of the home's cameras. Name it, start it,
and see at a glance whether it is recording; stop it in one tap. Follows [SYSTEM.md](SYSTEM.md),
§18 in particular. The recording itself is `web/src/camera.rs`.

## Principles

- **Recording is never hidden.** While the camera is on, three things say so: the badge on the
  picture, the status line under it, and the tab title (SYSTEM §18).
- **Stopping is one tap**, always in view, with no confirm: starting again is just as easy.
- **Waiting is not working.** A camera the owner hasn't approved says so, and says who does what.
- **Problems that need a hand get a notice** (can't reach the home, battery, heat, storage); the
  numbers stay in a closed "Details" fold.
- **The page never offers what can't work**: without a home there is no form and the camera isn't
  opened; Start is disabled only with the reason on the picture.

## Layout

One column, `max-width: 32rem`, centered:

1. h1: "Use this device as a camera" (off) or the camera's name (on); line "For <home>"; with several homes the one on
   this device's Wi-Fi, and "Somewhere else?" with the others (none or more than one there: "Where is
   this device?" and the homes).
2. The picture (SYSTEM §12 stage, `contain`, mirrored for the front lens): badge "Not recording"
   (off) / "● On" / "● Recording" (on; `--live` dot), "Someone is watching" top-right while live;
   messages on the picture; "Switch to front camera" / "Switch to back camera" (on-picture
   button, off only, with 2+ cameras).
3. **Off**: a notice if it was on ("The camera is off." / "This device isn't recording." or the
   danger "The camera stopped by itself." / cause + "Start it again below."); "Camera name" (hint
   "Where it is, like Front door. The family sees this name."); "Start camera" (primary, full
   width); three tips: "Plug it in." · "Point it at what you want to watch." · "Keep this page
   open and in front: locking the screen or closing the page stops the camera."
4. **On**: the status line (`--live` dot, headline `--fs-lg`, sub line muted); notices; "Stop
   camera" (danger-secondary, full width); "Keep this page open and in front. Locking the screen
   or closing the page stops the camera."; a "Details" fold.

- **Phone on its side** (under 30rem tall, from 40rem wide): the picture on the left, everything
  else on the right, so the status and Stop are on screen without scrolling.
- **No home here** (the server's page, or nothing found): only the h1 and the panel "This page
  can't find your home" / "Open Old Phone Home Cam on this device while it's on the home Wi-Fi, at the home
  computer's address. The owner sees that address in the home's details, under Open at home."
  While searching: "Looking for your home…".

## States and words

| On, and | Headline | Sub line | Notice |
|---|---|---|---|
| connecting | Camera on | "Connecting to the home computer…" | — |
| waiting for approval | Camera on | "Waiting for approval. It records here meanwhile." | warn: "Waiting for the owner to approve <name>." / "The owner approves it on the home's page in homecam. Until then it records here and sends the videos later." |
| in, quiet | Camera on | "Records a video when something moves." | — |
| in, movement | Recording a video | "Something moved. It records until things are still." | — |
| someone watching | (as above) | "Someone is watching live." | — |
| can't reach the home | Camera on | "Videos wait on this device for now." | warn: "Can't reach the home computer." / "It keeps recording here and sends the videos when it's back." |
| refused | Camera on | "Videos wait on this device for now." | danger: "The home computer refused this camera." / its reason |

Power and storage notices (one at a time, in this order): battery under 20% and not charging,
warn "The battery is low (15%)." / "Plug it in: the camera stops when the battery runs out."; hot,
warn "This device is hot." / "It records at lower quality to cool down. Move it out of the sun or
away from heat."; on battery, info "On battery: it records at lower quality." / "Plug it in for
full quality.". Storage failing: danger "Can't save videos on this device." / its reason.

Details: Home ("Sending to <home>", "Waiting for the owner's approval", "Can't reach the home
computer, trying again"), Videos since it started, Waiting to send ("Nothing" / "4.1 MB"),
Picture ("1280 × 720"), Power ("Battery 80%, charging").

| Off, because | Where | Words |
|---|---|---|
| camera blocked | on the picture | "Can't use the camera" / "Allow the camera for this page in your browser's settings, then try again." [Try again] |
| no camera | on the picture | "No camera found" / "This device has no camera this browser can use." [Try again] |
| plain address (not HTTPS) | on the picture | "This address can't use the camera" / "Browsers allow the camera only on a secure address." [Open the secure address] when the home has one, no "Try again" |
| camera busy | on the picture | "The camera is busy" / "Another app is using it. Close that app, then try again." [Try again] |
| opening (after 1 s) | on the picture | "Opening the camera…" / "If your browser asks to use the camera, choose Allow." |
| no name | under the field | "⚠ Give this camera a name." (over 60: "⚠ Use 60 characters or fewer.") |
| another tab runs it | under Start | "⚠ This browser already runs a camera in another tab. Use that tab, or close it and try again." |
| it stopped by itself | danger notice | the camera went away: "The camera was disconnected, or another app took it."; no video for 15 s: "The camera sent no video for 15 seconds. Another app may be using it."; started elsewhere: "This camera was started again somewhere else."; encoder: "This browser couldn't make the video (<reason>)." |

## Behaviour

- The page finds its home (`?site=`, or the only one on this network), then opens the camera
  for the preview; the lens and the name are remembered on this device.
- "Start camera": the name is checked, then the camera starts with the preview's stream. It
  records into this device at once and sends to the home computer when it can (approval, outages).
- One camera per browser: a second tab is refused.
- It stops by itself when the camera goes away, sends no video for 15 s, or is started again
  elsewhere; the page lets go of the camera and says why.

## Accessibility

- Titles: "Camera · Old Phone Home Cam" off, "● Camera on · Old Phone Home Cam" on.
- Start: "Camera on." said politely, focus on the h1. Stop: "Camera off.", focus on "Start camera".
  Stopped by itself: the notice's words said assertively, focus on "Start camera".
- The status line is `role="status"`; errors are `role="alert"` and tied to the field.
- A disabled Start is described by the message on the picture.
- Tab order off: Old Phone Home Cam, Camera name, Start camera (and the picture's buttons when shown).
