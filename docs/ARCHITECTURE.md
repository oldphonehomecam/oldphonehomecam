# homecam architecture

homecam turns devices with a camera into home cameras that keep only what moves. The home keeps
the video, and anyone at home watches it. This file is the base everything is built on: what
homecam is, its principles, its parts and their limits, and how they work. Each screen's design
is in [design/](design/README.md). Our server (the paid service) is described here as a part; its
code and its setup are not in this repository.

The proof of concept (Dec 2026) is the evidence behind it:

- a kitchen recording on this design since Dec 12;
- the Android app through five QA rounds on a real phone ([QA.md](QA.md)).

## Who it is for

| Part | Who sets it up | How |
|---|---|---|
| **The home** (home computer) | A developer, or anyone with an AI coding agent (Claude Code, Codex, Antigravity) | `./install.sh` on an always-on Linux computer, following the README |
| **Cameras and viewers** | Anyone in the house | The Android app, or a browser page; open, name it, Start; the owner approves |
| **Our server** | Today we run it, a test with one home; later anyone who pays | Self-service sign-up, with the paywall |

Cameras:

- **Phones:** the Android app.
- **Laptops, PCs and phones the app doesn't cover** (iPhones): a browser page.
- **A webcam on the home computer:** `homecamd camera`.

## Principles

1. **Keep movement, not time.** Full quality while something moves, a picture a minute otherwise.
   Store and send as little as possible. Movement covers 12 to 19 minutes of a day: continuous
   video is 99% an empty room.
2. **The home keeps the video.** Nothing needs the internet to record or to watch at home. Video
   leaves the house only where the owner says so.
3. **The home Wi-Fi is trusted.** Anyone on it can watch and can start a camera, so plugging in a
   camera or a viewer takes no login. The owner's password guards changes: approving and removing
   cameras, settings, deletes. A login to watch is in the backlog.
4. **The storage is the owner's to protect.** The home's video is plain files in a folder: on the
   home computer's disk or on a network share. Who can reach that folder is up to the owner. Layers
   that protect it (a system login of its own, access control, cloud storage) are in the backlog.
5. **One recording core.** Every camera records through `crates/recorder`; a device only supplies
   frames, an encoder and storage. A fix lands once for all cameras.
6. **One way in for cameras.** Every camera connects to the home computer and waits for the owner's
   approval. Removing it stops it. No camera writes into a store itself.
7. **Never silent.** A camera is recording, or it says why not: on the device, and to the owner.
   (On the device this holds; the owner isn't told yet when a camera is blind.)
8. **Recording is visible and stops in one step** where it happens: the notification, the desktop
   bar, the page.
9. **Nothing is lost to a dropped link.** Everything moves as pieces that are kept until the other
   side acknowledges them; a camera records into its outbox while its home is away.
10. **Encode once.** The camera encodes; stores keep and forward the bytes. Recaps are the only
    files a store makes, and they come from its pieces.
11. **Defaults for someone who never opens settings.** Settings are for the edges.
12. **Done means it ran on a real device.** Emulators and headless browsers come first; a real
    phone and a real home have the last word.
13. **Plain words.** What a person sees is in sentences they understand ([design/SYSTEM.md](design/SYSTEM.md) §11).
14. **The simplest path first.** What goes beyond it (security layers, alerts, other platforms)
    waits in the backlog until the simple path is proven.

## The parts

```text
 CAPTURE                     HOME (1 per house)                 OUR SERVER (paid, optional)
┌────────────────────┐      ┌───────────────────────┐         ┌──────────────────────────┐
│ Android app        │      │ homecamd computer     │         │ homecam-cloud            │
│ browser camera     │─────►│  store, approvals,    │────────►│  owner login, homes,     │
│ homecamd camera    │◄─────│  watching at home,    │◄────────│  off-home copy,          │
│  all on recorder   │ live │  live view, health    │ outside │  outside watching        │
└────────────────────┘      ├───────────────────────┤ viewing └────────────▲─────────────┘
                            │ homecamd recaps       │                      │
                            │  same store files     │                      │
                            └───────────▲───────────┘                      │
                                        │ home Wi-Fi                       │ outside
                            ┌───────────┴──────────────────────────────────┴───┐
                            │ the web app: watching (and the browser camera)   │
                            └──────────────────────────────────────────────────┘
```

| Part | Its job | Runs on |
|---|---|---|
| **Android app** | A phone as a camera, with the screen on or off | Android 8 and later; Google Play (testers) or the APK |
| **Browser camera** | A laptop, a PC or an unsupported phone as a camera, while its page is open | Chrome (checked); Firefox, Safari and the others in the backlog |
| **`homecamd camera`** | A webcam on a Linux computer, or a Raspberry Pi's own camera, as a camera | Linux with ffmpeg |
| **`homecamd tray`** | Shows on the desktop bar that the webcam records, and stops it | A Linux desktop |
| **`homecamd computer`** | The home: its store, which cameras may join, watching and live view at home, health, the link to our server | An always-on Linux or Windows computer |
| **`homecamd-recognition`** | Says what moved, for cameras that have it on (see Recognising what moved) | Started by the home computer, on its store |
| **`homecamd recaps`** | Each day's picture and 10 s video, at low priority | Next to the home computer, on its store |
| **`homecamd service`** | Keeps the home computer and the recaps running where there is no systemd, as a service | Windows |
| **`homecam-cloud`** | Outside watching, an off-home copy, the owner's login, joining a camera from away; home names (DNS) so every home's page has a real certificate (free) | Our machine only; not installable by others |
| **Web app** | Watching: cameras, videos, live view, recaps, health, settings; and the browser camera | Any browser; served by the home computer and the server |

Rules:

- The parts talk only through `crates/protocol`: pieces and messages. The one exception is recaps,
  which share the home computer's store files.
- A home has one program, `homecamd` (`crates/homecamd`): its first word says which part runs, each as its
  own process. A part has its own folder in each layer (`actions/camera/`, `actions/recaps/`, `services/recaps/`...).
  Only `homecamd-recognition` is a program of its own. What the home computer and our server both do is in
  `crates/shared`.
- Recaps never slow recording: their own process, low priority, capped threads. If they crash, the
  home computer goes on.
- A **home** is its home computer (or several, one in charge: see Several home computers) and its
  cameras. One server serves many homes, and every
  record carries its home id.
- **Our server is optional and ours.** A home works without it, on the home Wi-Fi only.
  - It is paid: outside watching, an off-home copy, and later notifications, many homes in one
    login and family sharing.
  - With the paywall: when payment stops, the account is read-only for 30 days, then deleted. A
    home's own folder is never touched.
- **Later:**
  - a cloud home computer (paid): the server is the home, for homes without a computer;
  - TODO, the Windows home computer in the Microsoft Store (decided 2026-12-26: later, after it passes on a real
    Windows). To find out first: whether the Store takes an app with a service, whether it then signs it (an
    installer of our own needs a paid certificate, or Windows warns people), and what it asks of the listing.

## Limits

| What | Limit |
|---|---|
| Home computer | A 1 GB RAM Linux computer, or 64-bit Windows 10 or later; under 100 MB per camera (a webcam or a Wi-Fi camera: about 160 MB); recaps build one at a time, about 160 MB |
| Recording | 1080p at 15 fps by default; 10 s before and 5 s after movement; a video splits at 10 minutes |
| Volume | About 0.5 to 0.9 GB a day per camera with the defaults (continuous video: 5.4) |
| Phone | Full quality when plugged in; on battery or hot, 720p at 10 fps at most |
| Outbox | 2 GB per camera; past it, the oldest pieces go |
| Store | Keeps everything until free space falls to the larger of 10% of the disk and 20 GB, then deletes the oldest video first |
| Coming back | A camera reconnects within about 10 s of its home returning |
| Detection | Finds movement; what moved only with recognition on, and not every time; about 1.5 s late (the 10 s before cover it). A screen or a TV in view records like movement |
| Home names | Let's Encrypt issues 50 certificates a week per registered domain: enough for few homes; many need the zone on the Public Suffix List |
| Not supported | An iPhone, or any phone browser, recording with the screen off or in the background; a home without an always-on home computer |

## Recording

What a camera keeps:

- **Videos while something moves.** When the detector sees movement, the camera keeps:
  - the 10 s before it (kept encoded, in memory);
  - everything until things are still;
  - 5 s after.

  A video is split at 10 minutes. Its pieces go out as they are made, so a camera taken or broken
  mid-video has already sent most of it.
- **Between videos:** a picture a minute (the default), or nothing. A setting per camera.
- **One picture per video:** its peak moment. The boxes around what moved are kept as data and drawn
  by the viewer.

How it records:

- **Quality:** a setting per camera; 1080p at 15 fps by default.
- **Codec:** H.264 at a target bitrate (1080p 4 Mbit/s, 720p 2.5 Mbit/s).
  - Some phones' browsers make only its simpler profiles: a browser camera asks for High, then Main,
    then Baseline, and uses VP9 on a device that makes no H.264.
- **Audio:** not recorded, and no camera uses its microphone. The owner can talk through a camera
  (see Talking through a camera).
- **Formats:** fragmented MP4 (CMAF) in 2-second pieces, each starting with a keyframe, which plays
  in every browser through Media Source Extensions; JPEG for pictures.
- **Which way is up:** the Android app turns what it records with the phone, from its motion sensor.
  - Lying flat (no side is up), it follows the screen.
  - The owner can fix the side in the camera's settings ("Picture").
  - A browser camera turns with its screen.
  - A video keeps the shape it started with; a turn reaches the next video.
- **Power:** on battery or hot, a camera records at 720p and 10 fps at most. It sends its battery
  and heat to the home, which shows them in Health.

The detector compares structure, not brightness, so lamps, sun and auto-exposure don't count as
movement. It looks at 2 small gray frames a second and needs movement in a burst: 3 moving frames,
each within 3 s of the last.

### The cameras

**Android app** (`android/`, Kotlin with `recorder` inside):

- **Recording:**
  - a foreground service with a notification that stays, so it records with the screen off and
    through Doze;
  - CameraX frames, the hardware H.264 encoder.
- **Finding the home:**
  - it looks for the home on the Wi-Fi (mDNS);
  - or it takes a typed address;
  - or it joins through our server, from away.
- **Saying what's wrong:** another app holding the camera ("Camera paused"), notifications off, no
  battery exemption, low battery, heat.
- **After an update or a phone restart while on,** a notification starts it again with one tap.
  Android lets a camera start only from the screen.
- **Its key** is a file in the app's private folder.

**Browser camera** (`web/src/actions/filming/`):

- WebCodecs encoding, the detector in WebAssembly, the outbox in the browser's private storage
  (OPFS, persistent).
- Browsers allow a camera only on a secure page, so the home computer serves the app over HTTPS on port
  8767:
  - by the home's name, with a real certificate (see Home names below): no warning;
  - by its address, with a self-signed certificate: each device accepts a warning once. The
    camera links use this only when the name doesn't answer (a router that blocks it).
- It records while its page is open and the screen is on: one camera page per browser.
- Its key is a P-256 key the browser can't export.

**`homecamd camera`** (Linux):

- ffmpeg reads the webcam and gives H.264 (the GPU's encoder when it works, else x264) and 2 JPEGs
  a second for the detector and the pictures.
- A Raspberry Pi's own camera (`INPUT_DEV=rpicam`) isn't a device ffmpeg can read: `rpicam-vid` reads
  it and pipes plain frames to ffmpeg. Their times are when they arrive, since the sensor's clock
  would drift from the computer's. Widths that are multiples of 128 (1280, 1920) have no padding.
- A Pi 4's own encoder is used only if it passes a try at start: 60 frames, every one of them back,
  with a keyframe every 2 s. A Pi 5 has none, and uses x264.
- `recorder` does the rest.
- `homecamd tray` shows it on the desktop bar and stops it in one click.

**Ready-made Wi-Fi cameras and recorders** (in `crates/homecamd/src`: `actions/wifi/`, `adapters/onvif/`, `models/rtsp/`): the owner adds
one on the home's page ([01-home.md](design/01-home.md)), and the home computer records it.

- **Finding it:** the home computer asks the network (ONVIF's WS-Discovery), or the owner types an
  address. ONVIF then says where the video is: for each picture the camera takes (a recorder has
  several), a large one to keep, up to 1080 lines and H.264 when it can, and its smallest one to look at. Without ONVIF, the addresses most makers use are tried, or
  the owner types a whole `rtsp://` address. Only addresses on a private network are asked.
- **Recording it:** the home computer keeps one `homecamd camera` running per camera, with `WIFI_CAMERA` instead of
  a webcam. To the home it's a camera like the others, with its own key.
- **Encode once, here too** (`actions/camera/kept.rs`, `models/mpeg_ts/`): the camera's video is kept as the camera made it
  and never opened. Movement is looked for in the small one, twice a second, and a picture is made out of the
  kept video only when the recording asks for one. Times are the camera's, put on this computer's clock:
  frames arrive in bursts, but were made evenly. A camera whose video can't be kept has it made again, with more
  work: one that isn't H.264, whose frames refer to later ones, or with 10 s and more between keyframes; or
  when the owner asks for a smaller video.
- **Its login** stays on that computer, in `<store>/wifi-cameras/<camera>/camera.json`, readable by the
  home's user only. It never goes to our server or to the home's other computers: it travels in `Msg::Wifi`,
  which only the home's own page takes, from the owner, at home. ffmpeg gets it on its input, since a
  program's arguments are there for everyone on the computer to see, and what ffmpeg says is passed on
  without it.
- **When it gives no video:** the camera counts as offline, and its settings say why: the login was refused,
  nothing answers, or it gives no video. It's tried again every 5 s; after a refused login every 5 minutes,
  since cameras lock out who tries too often.
- **Limits:** measured on a laptop with simulated 1080p cameras: about 2% of a core and 140 MB of memory each
  with their own video kept, where making it again takes about 35% and 290 MB. Without a small video to look at
  it's in between. Its microphone and its speaker aren't used. The computer it was added on records it: a spare
  that takes over doesn't. A camera whose address changes has to be added again.

## Moving the bytes

Everything that moves is a **piece**: a 2-second chunk of a video, a picture, a video's record, a
recap.

- Each piece is named by its SHA-256 and carries its home, camera, time range and video id.
- Every hop runs the same exchange: "I have X, Y, Z", "send me Y", the bytes, "stored".
- It is idempotent and resumes after any drop.
- The sender deletes its copy only after the receiver acknowledges it.

**Camera to home, on the home Wi-Fi only.** A camera talks only to its home computer, over a WebSocket:

- the Android app and `homecamd camera`, given `http://<home>:8766`, over TLS on port 8767 (below);
- browser cameras on `https://<home>:8767`.

Every connection proves the camera's key by signing a challenge. Video never crosses the internet
on its way home.

**Encrypted at home too** (`crates/recorder/src/adapters/socket/`). The Android app and `homecamd camera` ask the
address they were given where its secure page is, and send there. Its certificate is self-signed, so
the camera remembers it (its SHA-256) once the owner lets the camera in. From then on:

- it sends only to a computer with a certificate it knows, and never again without encryption:
  something else at that address gets nothing, and the camera records into itself meanwhile;
- the home says which certificates its other computers have (`Msg::Home`), so that a spare that takes
  over is known before it's needed.

What this doesn't stop: something that sits between the two the very first time. A home whose home computer
has no secure page (an old one) still gets plain HTTP. On the same machine nothing is encrypted.

**Finding the home:**

- The home computer announces itself on the Wi-Fi (mDNS `_homecam._tcp`, with the home's name and id).
- A browser camera uses the home computer's own page, opened from its address.
- A typed address works everywhere.
- **Joining from away** (the Android app): a phone that can't find its home lets the owner log in
  through our server. The server approves it on the home computer and gives it the home's addresses. The
  phone records into itself and sends once it is on the home Wi-Fi; the video never passes through
  the server.
- If the home's address changes, the Android app looks for the same home (by its id) after 20 s
  away.

**Home names.** A browser camera needs a secure page, and a secure page needs a certificate for a
name. Our server gives every home one, free:

- The home computer asks it once for an id (kept in its folder, `name.json`). Its page's name is its
  address with dashes, under that id: `192-168-1-194.<id>.home.<our domain>`.
- Our server answers DNS for that zone and reads the address back from the name. It answers only
  home-network addresses.
- The home computer gets a Let's Encrypt certificate for `*.<id>.home.<our domain>`, proving it with a TXT
  our server answers, and renews it every 60 days. The certificate names no address, so the public
  certificate logs show nothing about the home, and a new address needs no new certificate.
- The certificate's key stays on the home computer. The internet is needed only to get and renew it.
- A router that blocks public names pointing to home addresses ("DNS rebinding protection") breaks
  the name. The page checks that the name answers before it links to it, and links to the address
  (self-signed) when it doesn't.

**Home to our server.**

- The home computer keeps an outgoing WebSocket to the server; no router ports are opened.
- It forwards every video's record, its picture and the pictures between videos, and the video
  itself where the home keeps it on the server.
- The same connection carries outside watching: the server asks, the home computer answers.

**Live view** is on demand. Nothing streams while nobody watches. When someone does, the camera
forwards its recording stream, frame by frame, as fragmented MP4:

- through the home computer to viewers at home;
- through the server to viewers outside.

## Recognising what moved

Off unless the owner turns it on, camera by camera ("Recognise what moves", `CameraSettings::recognise`).
The home computer then says what moved: a **person**, a **pet**, a **bird** or a **vehicle**. It works as
a pre-processor: the heavy part happens at home, and only the label travels. The picture goes nowhere for it.

- **When:** a recording is finished and its picture is here. `homecamd-recognition` (`crates/recognition`) reads the
  picture and writes the record again, one `rev` higher, with `look`: the model's name and what it saw,
  how surely and where. That goes to the server like any record. Only recordings of the last day.
- **How:** the detector's boxes say where something moved. Up to two parts of the picture, with room
  around, go to the model at 640×640; what it finds counts only where something moved. That finds more
  than the whole picture does (68 of 89 cats against 53), and someone asleep on the sofa isn't taken for the curtain.
- **The model** is YOLO26n (10 MB, AGPL-3.0, 80 everyday things), run in Rust with RTen on one core. It's
  fetched once, from Hugging Face, when a camera first wants it, and checked against a fixed hash;
  `SEE_MODEL_URL` names another place. It's loaded while there is something to look at, then let go.
- **Its own process,** at the lowest priority, without the home computer's token: if it fails, the cameras stay
  connected and the home computer starts it again a minute later. It runs only on the computer in charge.
- **What it costs:** about 0.2 s of one core a recording, 45 MB of memory while it looks.
- **How right it is** (2026-12-26): in one home, on 116 pictures checked by eye, 70 of 89 cats and 6 of 8
  people, and 4 of 19 with nothing in them named anyway. On 60 public pictures of each kind: people 54,
  cats and dogs 49, birds 39, vehicles 39. It misses most in the dark. Cats and dogs are both "pet": it
  mixes them up.
- **What it's for:** choosing a day's best moments (`Recording::worth`): what was recognised counts more, and
  what moved without being anything it knows counts little. Recordings nobody looked at count as before.
  Nothing is ever deleted or left out of the list because of it.

Cameras that record straight to the server have no home computer to do this; the switch isn't shown.

## Talking through a camera

The owner holds a button under the live video, speaks and lets go; the camera plays it. One way, and
nothing of it is kept anywhere.

- **The message** (`crates/protocol/src/models/voice.rs`): at most 30 s, one channel, 16 kHz, 8 bits a sample
  (G.711 µ-law, about 16 KB a second), inside the owner action `Say`. Sent whole when the button
  comes up: on a bad link it arrives later, not in pieces.
- **Its way:** the page, our server when outside, the home computer (`Say` again, with a number), the
  camera. The camera answers `Said` when it starts to play, or why it can't; 20 s without that is a
  failure. Nothing else waits for the answer (`crates/shared/src/actions/voices.rs`).
- **Who:** the owner only. A camera says in its `Hello` whether it can (`talks`), so the button
  doesn't show for older ones. One message plays at a time.
- **Playing it:** a browser camera through Web Audio, once someone touched its page; the Android app
  on the phone's own speaker, setting the media volume while it plays; Linux with `paplay` or
  `aplay` (`SPEAKER=off` in `camera.env` turns it off).
- **Recording it** needs an https page (browsers' rule). The Android app doesn't offer it: it has no
  microphone permission.

## Several home computers

A home needs one. With another one on the same Wi-Fi, that one keeps a copy of everything and takes
over when the main one is off (`crates/homecamd/src/actions/computers/`). With one computer nothing of
this runs, and no page speaks of it.

**Joining.** `./install.sh --join` finds the home on the Wi-Fi and asks. Both computers show the same
4 digits; the owner lets it in on the home's page by comparing them. The digits come from both keys
and a number from each, one of them committed to before the other is known, so that something in
between can't make them match. New homes have their own id (`home-1a2b3c4d`), so two homes on one
Wi-Fi are never taken for one.

**In charge.** One computer is: the main one (the first, until the owner chooses another in Settings),
else the one that joined first. It does all a home's only computer does: it announces the home, takes
the cameras and viewers, links to our server and builds the recaps. The others send browsers on to
it and turn cameras away.

- They say they're alive every 5 s. After 30 s of silence the next one takes over. A restart or an
  update is shorter than that and changes nothing.
- One that comes back gets what it missed first, then takes over again.
- Cut off from each other, both are in charge and both record. That is harmless: when they meet, the
  recordings merge. So two are enough, and nothing needs a majority.

**The copy** goes both ways over one connection (`/ws/computer`, TLS; the later one connects):

- *Recordings:* the usual exchange (have, want, stored). Pieces are named by their content, so the
  same one twice is one. What happens now goes first, then the past, newest first. A computer with
  less space keeps the newest, by the same disk floor.
- *Settings,* with the time each changed: the newest wins. Approvals, the owner's password check,
  logins, deletes, what recaps were built from, and cameras' names and settings.
- *What opens the home:* the link to our server and the home's name with its certificate, into files
  only that user reads. The one in charge sends them.
- Certificates are self-signed, so each signs the one it sees with its own key: something in between
  has another certificate, and fails.

**Cameras** need no new approval. A phone tries the addresses it knows and, after 20 s, looks for the
home by its id on the Wi-Fi: it's with the spare about when that takes over, having recorded
into itself meanwhile. A browser camera learns the other computers' addresses from its own; over
HTTPS that works when the home has its name's certificate, which is for all of them.

**Taken out** by the owner, a computer forgets everything that opens the home and keeps the videos it
has. One that is off learns it when it connects again. If it may be in the wrong hands, change the
owner's password, and with our server make a new setup token.

Measured on a pretend network with real programs (2026-12-25): power cut to the spare in charge 26 s,
the phone back in the same moment; the main one back in charge 1 to 3 s after it started, up to 10 s
after a hard stop.

## Storage

- **Layout:** files under `<root>/<home_id>/<camera>/YYYY/MM/DD/`, named in UTC.
  - A SQLite index of videos, pieces and pictures can be rebuilt from the file names.
  - `homecam.json` at the top names the home, and a home computer refuses a folder of another home.
  - On a network share, `INDEX_FILE` keeps the index on the home computer's own disk.
  - On the home network the files are browsable as they are (`/files/` on the home computer's page,
    linked from the watch page): read-only, and only the home's folder, never the store's root
    (it holds the home computer's keys).
- **Time:** stored in UTC; each home has a time zone, and the viewer shows local time.
- **Where video is kept:** a setting per home, which a camera can override. At least one place is
  ticked.

  | Place | What it is |
  |---|---|
  | **Home** (default) | The home computer's folder |
  | **Server** | Our server's copy (paid) |
  | **Camera** | The camera itself; the home lists the video and fetches it while someone watches, keeping nothing. A camera that is off shows "on the camera, offline" |

  Each place can have a days limit. Video records, pictures and recaps go to every store the home
  has, whatever is ticked, so the history stays browsable everywhere.
- **Retention:** each store applies the disk floor (the larger of 10% and 20 GB free) and its days
  limit on its own, oldest video first. Pictures and records go last, and recap pictures stay for
  good.
- **Deletes reach everywhere.** The owner deleting a video removes it from the camera, the home computer
  and the server.
  - Each place remembers a delete for 7 days and passes it on again on every reconnect, so one
    that was away catches up.
  - Late pieces of a deleted video are acknowledged and dropped.

## Access

| Where | Who | What |
|---|---|---|
| Home Wi-Fi | Anyone on it | Watch live and the history; start a camera (it waits for approval) |
| Home Wi-Fi | The owner (password; a 30-day login per device) | Approve and remove cameras, settings, deletes |
| Outside | The owner, logged in on our server (password, optional 2FA code) | Everything, through the server |

- **What counts as the home Wi-Fi:** the home computer accepts a no-login connection only when the connection
  comes from its own network. Behind a reverse proxy (`PUBLIC_URL`), the proxy's
  `X-Forwarded-For` names who connects.
- **The owner's password:**
  - Set on the home computer at install.
  - With a server, the server's password, synced to the home computer as a hash, so owner actions also
    work while the internet is down.
  - Login guessing is limited per address.
- **Cameras:** a camera makes its key on first use, and its id comes from it.
  - Every new camera waits for the owner's approval.
  - From outside the home network, only a camera approved already (by the owner, or joined
    through the server) gets in, through the home's public address; there is no waiting list.
  - Removing a camera, even one still waiting, stops it with "The owner removed this camera from
    the home." It stays out: its reconnects are refused. Started again by a person, it asks again.
- **Grouping:** a home is one place, one Wi-Fi: its home computer and its cameras, one list by name. No
  rooms or tags. Cameras that record to our server without a home computer are in the home they were paired
  with; the server asks the owner once about one that comes from another internet connection than the
  rest ([design/01-home.md](design/01-home.md), the place question), and moves it with its videos.
  Pages say nothing about homes while there is only one.
- **Our server is trusted:** it sees plain video, for the homes that keep video there.

## Watching

- **The web app:** Rust with Leptos, rendered in the browser. The home computer and the server serve the
  same files plus an API. It can be added to a phone's home screen.
- **What it shows:**
  - each camera's videos by day and hour, with their pictures, and playback;
  - live view (about 0.5 to 2 s behind);
  - the day's recap;
  - saving a video as one MP4.
- **Health,** under each home:
  - the home computer, its link to our server and what is still to send;
  - the disks;
  - each camera: online, its last movement and picture, battery and heat.

  A one-line summary says "all good" or how many things to check.

## Day recaps

For each camera and finished day (in the home's time zone): a picture of up to 9 moments with their
times and an hourly activity strip, and a 10 s video of the best moments. A quiet day gets a
time-lapse of its pictures.

- **Built by** `homecamd recaps` on the home computer after midnight, for every finished day that
  has footage and no recap, newest first. ffmpeg draws them; a day takes a few seconds and about
  160 MB.
- **Rebuilt** only when footage for that day arrives late or the owner deletes a video from it.
  Losing old footage to the disk floor never rebuilds a recap.
- **Kept:** recaps are pieces, so they reach the server. Pictures are kept for good, videos for 90
  days.

## When things fail

| What fails | What happens |
|---|---|
| The home computer is down (off, crashed, stolen) | Cameras record into their outboxes and deliver when it returns. The server has what was forwarded before. A stolen home computer takes its video with it (the storage is the owner's to protect). |
| The main one of several home computers is down | After 30 s a spare takes over with a copy of everything; the main one catches up when it returns. |
| The internet is down | Recording and watching at home go on. Outside watching waits; the home computer queues for the server. |
| The camera's Wi-Fi drops | It records into its outbox and catches up within seconds of coming back. |
| Another app takes the phone's camera | The app and its notification say "Camera paused"; it records again when the camera is free. |
| The app is updated, or the phone restarts, while on | A notification "Camera off · tap to start the camera again" (Android allows no camera start from the background). |
| Android stops the app | The app says so when opened; the home sees the camera offline. |
| A browser camera's page closes or its screen locks | It stops; the home shows it offline. |
| The recap worker crashes | Recording and the home computer are unaffected; the next pass builds what is missing. |
| A disk reaches the floor | That store deletes its oldest video; other stores are unaffected. |
| The browser clears its storage | Avoided by asking for persistent storage; if it happens, the outbox is lost. |

## Saved videos

The page writes a video's details into the file as someone saves or shares it (`media::describe`,
`web/src/actions/playback/about_video.rs`), so older videos get them too and stored pieces stay as they are.

| Detail | A recording | A recap |
|---|---|---|
| Date | when its movement started | noon of its day, so that galleries in other time zones keep it on that day |
| Title | `Kitchen · Mon 21 Dec 2026, 20:15` | `Home · Recap of Mon 21 Dec 2026` |
| Artist | the camera | the home (one camera's recap: the camera) |
| Album | the home | the home |
| Comment | from when to when it moved | the day's cameras and how many videos each |

The date is in the MP4 headers (UTC, what Android and Windows read) and with the home's UTC offset
in the iTunes and Apple tags. A recording's length is written too: kept in fragments, its header
has none, and Android's gallery showed 0:00. Nothing says where the home is: no location, and no time zone name.

## Code

```text
crates/domain       homes, cameras, recordings, pieces, and their rules  native + wasm
crates/protocol     the contract: messages and binary frames             native + wasm
crates/detect       the detector and the grouping into videos            native + wasm
crates/media        fragmented MP4: writing and reading                  native + wasm
crates/recorder     the recording core of every camera                   native + Android + wasm
crates/recognition  recognising what moved, and its program              native
crates/storage      time, pieces, index, retention                       native
crates/platform     what each system does its own way                    native
crates/shared       what the home computer and our server both do         native
crates/homecamd     one program: computer, camera, recaps, tray, service native
android/            the Android camera app (Kotlin + recorder)
web/                the web app (watching + browser camera)              wasm
installer/          install.sh's steps
```

### Layers

Every program, the web app and the Android app have the same folders. Each may use itself and the ones
its row names, never one below it in this table. A folder exists only where there is something to put in it.

| Folder | What is in it | May use |
|---|---|---|
| `models/` | The nouns of the [dictionary](DICTIONARY.md) and their rules | nothing |
| `locales/` | The words people read, by area and language | nothing |
| `config/` | Settings and command lines, read once into types | `models` |
| `services/` | Decisions: no files, network or clock; the time is passed in | `models` |
| `adapters/` | Everything outside the program: HTTP, sockets, SQLite, ffmpeg, cameras, files, a browser's storage | `models`, `config` |
| `actions/` | What the program does, a file each: load, decide, save | all of the above |
| `components/`, `pages/` | Pieces of a screen, and the screens (web and Android) | all of the above |

- A file has at most 100 lines of code, each at most 120 characters wide; blank lines and comments don't count.
  Split a longer one by subject. It stays whole only when the two halves couldn't be understood apart, and the
  owner approves that (`tools/rules/size.toml`).
- Tests are in a file of their own next to it (`pick.rs`, `pick_tests.rs`).
- Database tables are in `.sql` files next to the adapter that uses them.
- A trait only where a test really swaps the part.
- The folders of one layer never use each other in a circle (`tools/rules/circles.py`). What every part
  shares while the program runs is in `actions/state/` (the server, this computer, the web app's homes),
  which uses no other folder of `actions`.
- A store or database is reached by subject, one handle each: `store.pieces().put(..)`,
  `store.settings().value(..)`, `db.homes()`. A struct that grows past one subject becomes parts of its own.
- In the web app only `adapters/` talk to the browser (`web_sys`, `js_sys`, `wasm_bindgen`); its actions
  use their functions and types (`[browser]` in `tools/rules/layers.toml`).
- `tools/rules/layers.toml` says the same to `./check.sh`, and which crate may use which.

Libraries: `axum` and `rustls` (with `instant-acme` for certificates), `rusqlite`, `mdns-sd`,
`leptos` 0.8 in the browser, CameraX and MediaCodec on Android, ffmpeg for webcams and recaps.
`./check.sh` runs the linters for every file type, our own rules (`tools/rules`) and the tests.
`e2e/run.sh` then uses the whole product as a person does: a home computer, a camera and a browser.

## The home computer on Windows

The same programs, built for Windows. What each system does its own way is in `crates/platform` (disk space, the
computer's name, private files, priority, the network's size, local time), in `adapters/ffmpeg/pipe.rs` and
`adapters/windows/` of `crates/homecamd`, and in `homecamd service`.

- **The installer** (`windows/`, made by `bin/package windows`) copies the programs and their ffmpeg, built from
  Debian's sources. `homecamd service set-up` does the rest: the settings in `%ProgramData%\Old Phone Home Cam`,
  the video in a folder of its own, both readable by the home and the administrators only; the way in through
  the firewall, from this network only; and the service.
- **The service** runs as LocalService, an account that can do little, also when nobody is logged in. It keeps
  the computer from going to sleep (`KEEP_AWAKE=no` in the settings: it doesn't), starts again what ends, and
  writes what the programs say in `logs`.
- **Programs that others start** (recorders, recognition, and under the service the home computer and the recaps) end when
  their input closes: told to, or because the one that started them is gone. The same on Linux.
- **Not there yet:** the computer's own webcam (its browser's camera page works), and the sign on the bar.

## Decided against

| What | Why |
|---|---|
| Continuous recording | 99% of it is an empty room |
| WebRTC between cameras and the home, through the server | One path on the home Wi-Fi is simpler and needs no internet |
| A browser camera writing a folder itself, without a home computer | Every camera goes through the home's approval and health |
| Finding homes by their public IP | Replaced by the home computer's own address, mDNS and joining through the server |
| Encrypting video so our server can't read it | Not now; the server is trusted for the homes that use it |
| Rooms or tags for cameras | One list by name is enough for a home |
| Re-encoding old video to save space | Encode once |
