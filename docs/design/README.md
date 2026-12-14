# Design round 1 (2026-12-13)

Each screen of the app went through the same loop, one screen at a time:

1. **What it is today**: `ux-spec.md`, a descriptive spec reverse-engineered from the code, the
   use cases (docs/QA-SPECS.md, docs/ARCHITECTURE.md) and screenshots (the ux-reverse-engineering
   skill). It describes; it doesn't judge.
2. **What it should be**: a cognitive UX redesign from that spec, the screenshots and a stated goal
   (the designer-cognitive skill, its grilling rounds answered with their recommended options).
   Four files: `UX_Layout_Blueprint.md`, `Interaction_Flow_Spec.md`,
   `EdgeCase_State_Playbook.md`, `Information_Architecture_Taxonomy.md`, plus `decisions.md`
   (each round's questions and the answer taken).
3. **Build it**: one agent applies the specs to the code.
4. **Critique**: a designer, with the specs and screenshots of the new build only, writes
   `critique-N.md`.
5. Relevant issues go back to step 3; otherwise the screen is done.

Shared visual rules (colors, type, spacing, buttons, wording) live in [SYSTEM.md](SYSTEM.md):
the first screen set them, and later screens follow and extend them.

| Screen | Where | Folder |
|---|---|---|
| Home overview | `/watch`: the home, its health, owner jobs, the cameras | [01-home](01-home/) |
| Camera view | `/watch#camera`: live, the day's periods, recap, settings | [02-camview](02-camview/) |
| Login | `/watch` from outside, logged out | [03-login](03-login/) |
| Camera page | `/camera`: this device as a camera | [04-camera](04-camera/) |
| Start page | `/` on the home network | [05-start](05-start/) |
| Android app | the app's one screen | [06-android](06-android/) |
