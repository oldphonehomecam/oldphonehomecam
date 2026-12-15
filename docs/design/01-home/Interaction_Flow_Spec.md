# Home overview: interaction flow

What happens on each action, in order. Layout: [UX_Layout_Blueprint.md](UX_Layout_Blueprint.md).
States: [EdgeCase_State_Playbook.md](EdgeCase_State_Playbook.md). Words:
[Information_Architecture_Taxonomy.md](Information_Architecture_Taxonomy.md).

Behaviour changes against today are marked **[change]**; each says which friction item it fixes.

## 1. Arrive and connect

1. `/watch` loads. The top bar shows at once ("homecam", right side empty until the role is
   known). `main` shows the loading skeleton (Playbook §1).
2. If the first connection takes over 1 s, "Connecting…" appears in `--fs-sm` muted under the
   skeleton title **[change, F-014: muted, not red]**.
3. Outcomes:
   - Connected as viewer (home Wi-Fi, no valid owner key): top bar right = "Owner log in";
     page as Blueprint §2 without F and H.
   - Connected as owner: top bar right = "Owner · Log out"; F and H shown.
   - Outside, not logged in: the login screen (03-login) replaces `main`. On its success the
     page connects again and lands here with the skeleton first.
   - Failure: banner per Playbook §1; the page keeps trying by itself (2 s, doubling up to 10 s on
     the home Wi-Fi, up to 30 s outside, as today).
4. Once connected, the camera list is read and Health is loaded at the same time. Cards render
   as soon as the list arrives; the status card shows "Checking…" until Health answers.

## 2. Keep up to date

- Camera list: re-read every 20 s while connected (as today), and **at once** after: coming back
  from a camera, a reconnect, an approval, a removal, a Video kept save.
- **[change, F-007]** A re-read updates names, online state and order in place. It never closes
  an open fold, never clears a form, never moves focus. (Today a change in the list rebuilds the
  home's whole block; that must stop: rebuild only what changed.)
- **[change, F-006]** Health: loaded on connect, every 60 s while the page is visible
  (`document.visibilityState === "visible"`), when the status card is opened, and after a
  reconnect. Closing the card does not reload it.
- Card pictures: fetched when the card first appears and again on each list re-read if the
  camera is online and its picture is older than 2 min. A new picture replaces the old one
  without a flash (swap when loaded).
- Relative times ("checked 1 min ago", "seen 3 h ago") tick every 30 s without a fetch.

## 3. Status card

| Trigger | Result |
|---|---|
| Tap / click / Enter / Space on the card | Toggles details; `aria-expanded` flips; label "Details ▾" ↔ "Hide ▴"; opening also reloads Health (the "checked" line shows "checking…" until the answer, then the new time) |
| Tap "More details ▾" inside | Toggles the details list; state kept while the page lives |
| Tap a link under "Open at home" | Opens that address in the same tab (as today) |
| Health answer changes while open | Text updates in place; open/closed states are kept |

Focus stays on the card button when toggling. The details are in the DOM only when open.

## 4. Waiting notice

"Review" scrolls the first waiting card into view (`scrollIntoView({block: "center"})`, smooth
unless reduced motion) and moves focus to its "Approve" button. The notice disappears when no
camera waits.

## 5. Waiting card: Approve and Remove **[change, F-012]**

**Approve**
1. Tap "Approve": both buttons disabled; Approve reads "Approving…" (`aria-busy`).
2. Success: the list is re-read; the camera becomes a normal card in its sorted place. That
   card shows "✓ Added." under its status line for 4 s (`--ok`, polite live region says "Porch
   added."). Focus goes to the new card. The notice updates or disappears.
3. Failure: buttons enabled again; error above them: "⚠ Couldn't approve: <reason>. Try again."
   (reasons in IA §5). Focus stays on Approve. Assertive live region reads the error.

**Remove (two steps)**
1. Tap "Remove": the action area becomes the confirm: "Remove Porch? It can ask to join again."
   + "Remove" (danger) + "Cancel" (quiet). Focus goes to "Cancel" (the safe choice).
2. "Cancel" or Escape: back to Approve / Remove, focus on "Remove".
3. "Remove" (danger): disabled, "Removing…". Success: the card leaves; polite live "Porch
   removed."; focus goes to the next waiting card's Approve, else the next card, else the grid's
   first card. Failure: back to the confirm with "⚠ Couldn't remove: <reason>. Try again."
4. The confirm closes by itself if the list says the camera is gone (approved or removed
   elsewhere).

**Disabled**: when the page is not connected or (outside) the home is offline, both buttons are
disabled and the card shows "You can approve when the home is back online." in `--fs-sm` muted
above them.

## 6. Video kept **[change, F-001, F-002, F-003, F-017]**

**Closed row text** (always from the **saved** setting):
- Line 1, places in this order, joined with commas and "and", first letter capital: "On each
  camera", "at home", "on the server". Examples: "At home and on the server"; "On each camera,
  at home and on the server".
- Line 2, one part per saved place, joined with " · ":
  - camera: "Cameras: 7 days, up to 8 GB each" / days empty: "Cameras: up to 8 GB each"
  - home: "Home: 30 days" / empty: "Home: until space runs low"
  - server: "Server: 30 days" / empty: "Server: until space runs low"
- If the form has changes not saved: badge "Not saved" (warn) after the title, also when
  closed.

**Open**
1. Tap the row: the form opens with the saved values (or the unsaved edits, if any). Focus stays
   on the row button.
2. Ticking a place shows its day field (and, for cameras, the GB field) right under it; unticking
   hides them but keeps their values.
3. Typing changes nothing outside the form; the closed text keeps the saved setting.
4. When any limit gets stricter than saved (a days value set where it was empty, or lowered; GB
   lowered), the warning strip shows before Save, one line per place:
   "Saving deletes video older than 7 days at home." / "…on the server." / "…on each camera." and
   for GB: "Cameras may delete their oldest video to fit in 4 GB."
5. "Cancel" (quiet, only when something changed): restores the saved values, hides the warning
   and the badge; the form stays open; focus to the first checkbox.

**Save**
1. Check in the browser, in order; on the first failure show the error, focus that field, send
   nothing:
   - no place ticked (the server place ignored when the home has none): "⚠ Pick at least one
     place." under the group; focus the first checkbox.
   - a days field not empty and not a whole number of 1 or more: "⚠ Use a whole number of days,
     or leave it empty." under that field.
   - GB not a whole number of 1 or more: "⚠ Use at least 1 GB." under that field.
2. Send: Save reads "Saving…", disabled; the fields are `disabled` while saving, so what was
   sent is what shows.
3. Success: the panel **stays open**; fields enabled; values = saved; "✓ Saved." beside the
   buttons for 4 s (polite live region "Video kept saved."); closed-row text updates; badge and
   warning go; Cancel hides. Focus stays on Save.
4. Failure: "⚠ Couldn't save: <reason>. Your changes are still here; try again." beside the
   buttons (assertive). Fields and edits kept. Focus on Save.

Empty days save as 0; a 0 already saved shows as empty (same data as today: 0 = no day limit).

**Disabled**: not connected, or the home offline (outside): Save disabled and a line above the
buttons: "The home is offline. You can save when it's back." Edits are still allowed.

## 7. Owner log in, log out **[change, F-011, F-020]**

**Log in (home Wi-Fi viewer)**
1. "Owner log in" (top bar) opens the panel at the top of `main` (Blueprint §3), scrolls to top,
   focuses the password field. The button in the top bar gets `aria-expanded="true"`; tapping it
   again closes the panel.
2. Enter or "Log in": the button reads "Logging in…", disabled.
3. Wrong: "⚠ That password didn't work. Check it and try again." with the tries-left and wait
   messages of the login page (03-login Playbook §2, which replaced the "After 5 wrong tries…"
   sentence; the home computer answers with tries left and the wait like the server). The field
   is cleared and focused.
4. Right: panel closes; top bar shows "Owner · Log out"; F and H appear; polite live region
   "Logged in as the owner."; focus to the h1 (`tabindex="-1"`). The key is kept in this browser
   for 30 days (as today).
5. "Cancel" or Escape: closes the panel, clears the field, focus back to "Owner log in".

**Log out (owner)**
- Home Wi-Fi: forget the owner key in this browser; F and H disappear; top bar back to "Owner
  log in"; polite "Logged out."; focus to "Owner log in". No confirm (easy to undo).
- Outside: ask the server to end the login (a new endpoint that clears the login cookie), then
  show the login screen. If that call fails: keep the page and show "⚠ Couldn't log out: <reason>.
  Try again." under the top bar in the banner slot (danger, closes on retry).

**Owner key expired (home Wi-Fi)**: when a stored key is refused, show an info banner (surface
tone, no dot): "Your owner login has ended. Log in again to make changes." with a quiet "Log in"
that opens the panel and a quiet "OK" that closes the banner.

## 8. Open a camera, come back **[change, F-019, F-007]**

1. Tap / Enter on a camera card: remember `scrollY` and the camera's id; push `#camera` (as
   today); the camera view (02-camview) replaces the page; scroll to top.
2. Waiting cards don't open anything.
3. Back (browser, phone gesture, or the camera view's "‹ Cameras"): the overview shows again,
   scroll is restored to the saved `scrollY` (after layout), focus goes to the opened camera's
   card (`preventScroll: true`), and the camera list is re-read at once (a rename made in camera
   settings shows within a second).
4. The overview stays mounted while the camera view shows (as today), so open folds and unsaved
   edits survive the round trip.

## 9. Focus order (keyboard)

1. "homecam" → 2. owner control(s) → 3. (owner log-in panel fields, when open) → 4. status card
→ 5. inside details when open: "More details", then links → 6. notice "Review" → 7. cards in
grid order; inside a waiting card: Approve, Remove → 8. "Video kept" row → 9. form fields in
visual order, Save, Cancel.

Escape closes the innermost open thing: the Remove confirm, then the owner log-in panel. Folds
(status card, Video kept) close with their own button, not Escape.

## 10. Accessibility behaviours **[change, F-018]**

- Two live regions per page, visually hidden: polite (connection back, saved, added, removed,
  logged in/out) and assertive (errors). Each message is set once, not repeated on re-reads.
- The banner uses `role="status"` (warn) or `role="alert"` (danger).
- Cards: `<button>` with the accessible name from Blueprint §6; the picture `alt=""`.
- Status card: `<button aria-expanded aria-controls>`; the headline and sub line are its name
  ("Garage is offline. Seen 3 h ago, checked 1 min ago. Details").
- Every input has a `<label>`; hints and errors via `aria-describedby`; `aria-invalid` on error.
- Contrast and target sizes from SYSTEM.md; dots always with words.
- Nothing depends on hover.
