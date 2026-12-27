# Start page

`/`: the front door. On the home computer's own address it names the home and offers its two jobs;
anywhere else (the server) it is the way in to watch. Follows [SYSTEM.md](SYSTEM.md).

## Principles

- **Which home, then what to do.** The home's name is the h1; the jobs are two cards, nothing else.
- **Nothing offered fails.** The camera needs a secure address (HTTPS): on a plain address the
  camera card goes to the home computer's secure address, and without one it says why, not a link.
- **Outside, one way in**, and a line on how the home is reached at home.

## Layout

One column, `max-width: 32rem`, centered. The home computer tells its name and its secure address
in `/api/discover` (`secure`); the server tells no home.

- **At home**: h1 the home's name; lead "You're on this home's Wi-Fi." (muted); two link cards,
  stacked, full width (1 px `--border`, `--r-lg`, padding `--sp-4`; title `--fs-lg` 600 in
  `--accent` with a "›" screen readers skip; one line in `--text`):
  - "Watch the cameras" / "Live, and the day's videos." → `/watch?site=<home>`
  - "Use this device as a camera" / "Record what this phone or computer sees, for the home." →
    `/camera?site=<home>`; on a plain address → `<secure>/camera?site=<home>` with a muted line
    "Opens the home computer's secure address. The browser warns about it once."; with no secure
    address, a `--surface` panel instead of a link: "Not available on this home yet: cameras need
    the home computer's secure address. The owner can turn it on."
- **Outside**: h1 "Old Phone Home Cam"; lead "Home security cameras. The videos stay at home."; "Watch your
  home" (primary, full width, → `/watch`, which asks to log in); an empty-state panel "At home?" /
  "On the home Wi-Fi, open Old Phone Home Cam at the home computer's address to watch without logging in, or
  to use this device as a camera. The owner sees that address in the home's details, under Open
  at home."
- **Signed in on the server**: h1 the home's name ("Your cameras" with none or several); three cards:
  "Watch the cameras", "Use this device as a camera", "Settings" / "Your cameras, password and plan."
- **While asking**: h1 "Old Phone Home Cam", lead "Looking for your home…".

## Set up

A home without an owner password, opened in a browser on the home computer itself (`http://localhost:8766`; the
Windows installer opens it): in place of the jobs, "Set up your home" / "This computer keeps your cameras'
video.", and a panel: "What the family will call it" ("Home"), "Owner password", "The same password again", "Show
passwords", and "It adds cameras and changes settings. At home the family watches without it. Keep it somewhere
safe: nobody can send you a new one." + "Set up".

Errors, under their field: "⚠ Give your home a name." / "⚠ Use at least 10 characters." / "⚠ The two passwords
differ.".

Then "<home> is ready" / "Now add a camera: an old phone, a laptop, or a Wi-Fi camera you have.", the address to
open "On your phone", and "Go to your home". This browser is logged in as the owner.

It's offered once, and only there: the home computer refuses it from the network, from another site's page, and
once there is an owner. Elsewhere "No owner yet" says where to set it.

## Accessibility

- Title "<home> · Old Phone Home Cam" at home, "Old Phone Home Cam" otherwise.
- Each card is one link; its accessible name is its words. Tab order: homecam, the cards in order.
- The focus ring (SYSTEM §8) goes around the whole card.
