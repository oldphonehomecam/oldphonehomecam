# Design

What the web app's screens should be, kept as small as possible:

- [SYSTEM.md](SYSTEM.md): the shared visual rules (colors, type, spacing, buttons, wording, and
  the shared parts: player, hour bar, rows, confirm, sub-screens, the recording sign). Every
  screen follows it.
- One spec per screen: its principles, layout, behaviour, states with their exact words, and
  accessibility. The code is the source for sizes and details; a spec holds only what is settled
  or hard to change.
- [ux-gaps.md](ux-gaps.md): what a walk through the web and Android apps found missing (back,
  navigation, first run, owner jobs), by priority. Not fixed yet.

| Screen | Where | Spec |
|---|---|---|
| Home overview | `/watch`: the home, its health, owner jobs, the cameras | [01-home.md](01-home.md) |
| Camera view | `/watch#camera=…`: live, the day's videos, settings | [02-camview.md](02-camview.md) |
| Login | `/watch` from outside, logged out | [03-login.md](03-login.md) |
| Camera page | `/camera`: this device as a camera | [04-camera.md](04-camera.md) |
| Start page | `/`: the home and its two jobs, or the way in | [05-start.md](05-start.md) |
| Settings | `/settings`: the home, its cameras, the account | [09-settings.md](09-settings.md) |
| Android app | the app's one screen: this phone as a camera | [06-android.md](06-android.md) |
| Landing page | oldphonehomecam.com: the pitch, free and cloud | [07-landing.md](07-landing.md) |
| Play Store page | the Android app's Google Play listing and console forms | [08-play-store.md](08-play-store.md) |
| The redesign of Dec 2026 | `/watch`, `/settings`, `/camera` as released 2026-12-27; wins over 01, 02, 04, 09 | [10-redesign.md](10-redesign.md) |

## How a screen is designed

1. **As it is**: a descriptive spec of today's screen, from the code and screenshots.
2. **As it should be**: a redesign from that spec and a stated goal, with its questions and the
   answers taken.
3. **Build it.**
4. **Critique**: a designer checks the running build against the redesign.
5. Relevant issues go back to step 3; otherwise the screen is done.

Steps 1-4 can use as many files as they need (specs, decisions, critiques, screenshots). They live
in `docs/design/work/`, which git ignores. Only the result reaches main: the screen's one spec,
and any new shared rule in SYSTEM.md, both kept consistent with the build.
