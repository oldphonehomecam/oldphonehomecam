# Landing page (oldphonehomecam.com)

The public page that turns a search for "old phone security camera" into a home that records. This
spec holds the page's decisions and its words; the look follows [SYSTEM.md](SYSTEM.md) and is
designed when the page is built. Decided 2026-12-15.

## Decisions

| What | Decided |
|---|---|
| **Name** | **Old Phone Home Cam**, on the page and everywhere a person sees the product (app label, page titles, notifications). The code keeps `homecam` |
| **Voice** | First person, "I": one person built it and runs the cloud |
| **Model** | Open core. The home computer, the cameras and the web app are free and open source (AGPL-3.0). The cloud is closed and paid |
| **Who comes** | People who search for "old phone security camera" (most aren't developers), and developers with an AI coding agent |
| **Order** | Free first: the main button copies the setup prompt. The cloud plan has its own section further down |
| **Cloud plan** | $3 a month or $29 a year per home, first month free (decided 2026-12-27, from the market study and the cost model in `work/market/PRICING.md`). Either I run the home for you (no computer needed) or I keep a copy of yours. Watch from anywhere. 100 GB, kept up to 180 days; more room at $2 a month (or $19 a year) per 100 GB |
| **Paying** | A Stripe Payment Link; the account is made by hand after payment. Cancel, card and receipts through the Stripe customer portal |
| **Support** | GitHub issues. Billing through the Stripe portal. One private contact, [CONTACT EMAIL], only for privacy, account, refund and legal matters ([docs/legal/](../legal/)) |
| **Limits** | Not a section of their own: they are answered in the questions |
| **Story** | Right under the hero. The app it replaced is not named there |
| **Comparison** | A short table with Ring and Alfred, facts only, including where they beat us (watching from outside, alerts) |
| **Positioning** | Lead with owning your recordings: every recording free to watch, no ads, nothing hidden. "Free", "no subscription", "privacy" and "AI" alone are what every competitor says. The AI agent stays in the setup section. Decided 2026-12-27 from the market study (`work/market/REPORT.md`, git-ignored) |
| **Pictures** | Staged screenshots of the real product (an empty room or a pet), and a photo of a real old phone on a shelf. Never footage of real people |
| **Launch** | Live as soon as it's built, with no waitlist. It assumes the public repo (without the server code), the AI-agent README, the APK download and the hosted home exist |
| **Language** | English |

## Languages and currencies (2026-12-27)

- Five languages: English at `/`, Spanish `/es/`, Brazilian Portuguese `/pt/`, German `/de/`, French
  `/fr/`. Chosen for reach per language: English, plus Spanish and Portuguese (Android-heavy,
  price-driven Latin America), plus German and French (Europe's paying, privacy-minded buyers).
- All page text is in `i18n/<lang>.toml` of the site; install guides and doors are
  `content/install/<name>.<lang>.md` and `content/join/<name>.<lang>.md`. A new English sentence
  needs its four translations, or that language shows nothing for it (the build warns with
  `--printI18nWarnings`). Each language has its own search phrases in its title and headline.
- Privacy and terms are translated too (`content/{privacy,terms}/index.<lang>.md`), each saying
  under its date that the English version applies if they differ. Their dates are ISO in
  `hugo.toml` and shown in each language's format. A change to the English legal text needs the
  same change in the four translations.
- Prices by language: English and Spanish in US dollars ($3 / $29, more room $2 / $19);
  Portuguese in reais (R$ 15 / R$ 149, R$ 10 / R$ 99); German and French in euros (3 € / 29 €,
  2 € / 19 €). A note under the plans names the other two and says the payment page shows any
  other currency. The comparison table stays in US dollars in every language, since it compares
  US prices. Stripe setup: the server repo's `docs/STRIPE-SETUP.md`, "Currencies".
- Under the plans, a line gives the price in the visitor's own currency, guessed from the browser's
  language setting (es-MX → pesos; nothing stored or sent). Exact for USD, BRL and EUR; "about"
  for MXN, GBP, CAD, AUD and CHF, from `data/rates.toml` (ECB rates, refresh now and then) plus
  3% for Stripe's conversion. Hidden when the visitor's currency is the page's, or unknown.
- One line names how people pay: card, Apple Pay or Google Pay on a Stripe page, and the free
  Android app on Google Play.

## Search

- **Title:** Old Phone Home Cam: turn old phones into free home security cameras
- **Description:** Turn the old Android phones and laptops in your drawer into home security
  cameras that keep only what moves. Free and open source, no ads, and every recording stays in
  your house.
- The H1 and the questions carry the searches: "old phone security camera", "turn old laptop into
  security camera", and alternatives to a camera subscription.

## The page, in order

The words below are the copy. *Italics* describe what isn't text.

### 1. Hero

**Your old phones are home cameras. Your recordings stay yours.**

Turn the old Android phones and laptops in your drawer into security cameras that keep only what
moves. Free and open source, with no ads: every recording is yours to watch, and your video stays
in your house.

[ **Copy the setup prompt** ]  See what you can use · Or let me run it: $3/month

*Under the button:* Paste it into Claude Code, Codex or any AI coding agent, on a Linux computer
that stays on.

*Picture: the watch page with three cameras, one live.*

### 2. Why I built it

I used a phone camera app for years. When I paid for its subscription again, the browser viewer
I relied on had been cut back, even on the paid plan. So I built my own, to never need them again.
It has recorded my kitchen every day since December 2026, and it's free for anyone who wants it.

### 3. How it works

*Two short paths side by side.*

### Free, on your own computer

1. Paste the setup prompt into your AI agent, on a Linux computer that stays on.
2. Open the app on an old Android phone, or the camera page on any laptop, and press Start.
   Approve it once.
3. Watch on any phone or computer at home: live, the day's videos and a recap of each day.

### With my cloud, no computer needed

1. Subscribe: $3 a month or $29 a year, the first month free.
2. Open the app on your old phones and press Start.
3. Watch from anywhere.

### 4. Why it's different

- **It keeps movement, not hours of an empty room.** Full quality while something moves, with the
  10 seconds before it, and a picture a minute otherwise. About 0.5 to 0.9 GB a day per camera,
  where recording all day takes 5.4 GB. Lamps, sunlight and the camera's own brightness changes
  don't count as movement. Each day also becomes a short recap for each camera.
- **Every recording is yours to watch.** Every camera, every video and each day's recap, free to
  watch at home, with no ads and no plan to buy. Nothing leaves the house unless you choose the
  cloud.
- **Nothing is lost when the Wi-Fi drops.** A camera keeps recording while it's cut off, up to
  2 GB, and sends it all when it's back.
- **No logins to watch at home.** Anyone on your home Wi-Fi can watch. Only the owner approves
  cameras and deletes video.
- **Your video is plain files.** Folders by camera and by day, on your computer, open from the
  watch page. Copy them and back them up with what you already use.
- **Recording is never hidden, and never fails silently.** A phone or laptop shows that it's
  recording the whole time, and whoever is there can stop it in one tap. If a camera stops, the
  page says why.

### 5. Install it on what you have

A home needs a home computer and at least one camera. Each device has its own page with the steps.

*A card per device, in three groups: its name, what it gives you in a line, and a link to its install
page. The cards and the pages come from the same files (`content/install/*.md` in the site), so they
can't disagree.*

| Group | Device (page under `/install/`) |
|---|---|
| The home computer | A Linux computer (`home-computer`), a Raspberry Pi (`raspberry-pi`), a second computer as a spare (`spare-computer`) |
| Cameras | An Android phone or tablet (`android`), a laptop or PC (`laptop`), a Wi-Fi camera or recorder (`wifi-camera`), a webcam on the home computer (`webcam`), an iPhone or iPad (`iphone`) |
| To watch | Any phone, tablet or computer (`watch`) |

*The site talks about what a person can do today, as a finished product (decided 2026-12-26): no states
like "not tried yet", and no roadmap. It never says something was tried when it wasn't: it gives what each
device needs. What has and hasn't been tried is in the release notes and in AGENTS.md.*

*No "coming soon" or pending state anywhere (decided 2026-12-27). What can't be had yet is shown as
if it exists, and its link opens a **fake door** (`content/join/` in the site): a page that says
"You're early", why it isn't open today, and one button that emails the contact address with the
door's name in the subject. No payment, no form, no tracking: the inbox counts the interest. Doors
today: the cloud sign-up (`/join/cloud/`), the Android app on Google Play (`/join/android/`) and free
watching from outside (`/join/outside/`). Each real address replaces its door through `hugo.toml`
(`stripePaymentUrl`, `androidAppUrl`, `outsideUrl`); the list to build is TODO.md in the server repo.*

*Then a table, "What each kind of camera gives you": the browser page, a Wi-Fi camera and the webcam, by what it takes to
install, the screen off, the Wi-Fi dropping, a restart, and what each is good for.*

**Each install page,** in this order: what you get, what you need, the steps, how to check that it
works, and what to do if something's wrong. Commands have a Copy button.

*Why iOS 26: the camera page keeps its videos with `createWritable`, which Safari has since 26
(MDN's compatibility data, checked 2026-12-26). Watching needs `ManagedMediaSource`, iOS 17.1.*

### 6. Set it up with your AI agent

*The main button's target: the prompt in a copy box.*

```text
Set up Old Phone Home Cam on this Linux computer as my home camera hub.
Clone https://github.com/<org>/<repo> and follow "Setting up a home"
in its AGENTS.md, step by step.
```

What it does:

- asks you what to call the home and where to keep the video;
- checks what the computer has and installs what's missing (you run the one command that needs
  your computer's password);
- builds and starts it, and starts it again after a restart;
- gives your home a secure address, free;
- tells you how to open the way in for your home Wi-Fi, if the computer's firewall is on;
- leaves the owner password to you, in your own terminal: the AI never sees it;
- tells you the address to open on your phone.

You need a Linux computer that stays on, with 1 GB of memory (an old laptop or a mini PC), and
about 0.5 to 0.9 GB of disk per camera per day. When space runs low it deletes the oldest video
first.

Rather do it by hand? Clone the repo and run `./install.sh`.

### 7. Compared

| | **Old Phone Home Cam** | **Ring** | **Alfred** |
|---|---|---|---|
| Cameras | The phones, laptops and Wi-Fi cameras you have | Ring cameras, bought | Phones, tablets and computers you have, and Alfred's own cameras |
| Free | Everything at home, every camera, with no ads | Live view, alerts and talking; no recording without a plan | Up to 2 cameras, with ads; watching recordings in the app needs a plan |
| Paid | $3/month or $29/year per home, all cameras | $4.99/month one camera, $9.99 all cameras at one place | $5.99/month up to 4 cameras, more with Plus |
| Video kept in the cloud | Up to 180 days, within 100 GB | Up to 180 days | 14 or 30 days (by plan) |
| Where the video can live | Your computer, as plain files, or my cloud | Ring's cloud | Alfred's cloud |
| Watch from outside the home | Live, free; recordings with the cloud | Yes | Yes |
| Alerts | No | Yes | Yes |
| Open source | Yes (AGPL-3.0) | No | No |

*Under the table:* US prices, checked on ring.com and alfred.camera on 27 December 2026.

Sources, checked 2026-12-27 (details and links in `work/market/REPORT.md`): Ring's free tier in
its own words, "The only thing you don't get without a Ring Protect Plan is cloud video history
and related recording features" (ring.com/blog, 2026-07-16); Ring Solo $4.99 and Multi $9.99
(the 2026 names); Alfred's 2026 limits, 2 cameras free and 4 on Standard at $5.99/month
(support.alfred.camera, "2026 Plan and Pricing"); Alfred's paywall on watching recordings in the
app (its Nov 2023 notice). Alfred's yearly price differs by source and a sale was on, so the
table gives the monthly one. Ring's US plans page redirects by country from here: recheck it from
a US connection when the table changes.

### 8. Free or cloud

| | **Free**, open source | **Cloud**, $3/month per home ($29/year) |
|---|---|---|
| Record and keep video | On your computer | On your computer, or with me |
| Watch at home, live view, recaps | ✓ | ✓ |
| A secure address for your home | ✓ | ✓ |
| Watch from anywhere | Live, free (door: `/join/outside/`) | ✓ |
| No computer needed | | ✓ |
| A copy away from home | | ✓, 100 GB, kept up to 180 days |
| More room | As much as your disk holds | $2/month for each extra 100 GB |
| | [ Copy the setup prompt ] | [ Start the free month ] |

Until there is a payment page, "Start the free month" opens the cloud's fake door (`/join/cloud/`).

*Under the table:* Cancel any time in the billing portal. When a subscription ends, its account
is read-only for 30 days, then deleted. Video on your own computer is never touched.

### 9. Questions

In four groups, two columns on a wide screen.

#### Getting started

**Can I use an old phone as a security camera?**
Yes. Open your home's page on it and press Start. Leave it on its charger, pointed at the room, with the
page open.

**Can I turn an old laptop into a security camera?**
Yes, two ways. Open the camera page in its browser and leave it open, or make the laptop itself
the home computer and use its webcam.

**Can I use the Wi-Fi cameras I already have?**
Yes, if they work with RTSP or ONVIF. Add them on your home's page with their own password. A recorder brings
all its cameras at once. Ring, Nest and others that work only through their maker's cloud can't be added.

**Does it work on an iPhone?**
Yes, in Safari. You can watch from iOS 17.1, and use it as a camera from iOS 26, with the page open and
the screen on.

**Which computer can be the home computer?**
One with Linux: an old laptop, a mini PC or a Raspberry Pi. Your other computers can be cameras, and watch.

**Do I need an app on the phone?**
No, the phone's browser is enough. To record with the screen off, get the app on Google Play (door:
`/join/android/`).

#### What it can do

**Can I talk to my pet through the camera?**
Yes. While you watch live in your browser, hold the button, speak and let go: the camera plays it
on its speaker. You choose how loud. Only the owner can talk, and nothing you say is kept. From
outside your home, it needs the cloud.

**Do I have to watch hours of video to know what happened?**
No. Each day becomes a short recap for each camera. With the cloud, you get one for the whole
home, with the day's best moments, by email every morning.

**Can I save or share a video?**
Yes, as a normal video file. It carries the date, the camera and the home's name, so your gallery
can put it on the right day. It never includes your location.

**Can I use it in more than one place?**
Yes. Each place has its own cameras. With the cloud, they're all on one page, grouped by home.

**Does it know what moved?**
Yes, if you turn it on for a camera. It marks videos with Person, Pet, Bird or Vehicle. Your home computer
does the looking, so your pictures stay there. It misses some, and it still records everything that moves,
a TV included, so point cameras away from screens.

**Can I watch from outside my home?**
Yes. Live view from anywhere is free: link your home (door: `/join/outside/`). Watching recordings from
outside, and a copy away from home, come with the cloud.

**Will it send me alerts?**
No. The page tells you when a camera is offline or something needs attention.

**Does it record sound?**
No. Cameras never use their microphone. You can talk through one, but not listen.

#### When things go wrong

**What if the Wi-Fi or the home computer goes off?**
Cameras keep recording on their own, up to 2 GB each, and send it all when it's back.

**Is it safe to leave an old phone plugged in all the time?**
Yes, with some care. Keep it out of the sun and on a hard surface, and turn on its charge limit if
it has one (often called battery protection). If its battery swells or it gets hot, unplug it and
stop using it as a camera.

**What if my home computer breaks?**
Add a second one as a spare. It keeps a copy of everything and takes over in about 30 seconds.

**Does it work without the internet?**
On your own computer, yes: recording and watching at home need only your Wi-Fi.

**How much storage does it use?**
About 0.5 to 0.9 GB a day per camera, because it keeps video only while something moves. A 500 GB
disk holds well over a year of one camera.

**I need help.**
Open an issue on GitHub. For billing, use the billing portal linked in your receipt. For privacy,
account or refund problems that can't be public, write to [CONTACT EMAIL].

#### Privacy and price

**What does your server know about my home?**
Without the cloud: a random name for your home, so it gets a secure address, and a short code
each time that address's certificate renews. When a phone looks the name up, my server answers
with your home's address on your Wi-Fi, which is part of the name itself; it doesn't keep it.
Never video, never pictures. With the cloud: what [the privacy policy](../legal/privacy.md) lists.

**Can someone be recorded without knowing?**
It isn't made for that. A phone shows a notification the whole time it records, and whoever holds
it can stop it there. Tell the people at home where the cameras are.

**Is it really free, or do I need a subscription?**
It's free at home, with no subscription, no ads, and as many cameras as your computer can
handle. The home computer, the Android app and the web app
(watching and the camera page) are open source (AGPL-3.0) and stay free. The cloud is for
watching from anywhere, a copy away from home, or not running a computer at all. That's what I
earn from.

### 10. Footer

Old Phone Home Cam · Read the code (AGPL-3.0) · Get the Android app · Help (GitHub issues) ·
Billing · Privacy · Terms · Contact ([CONTACT EMAIL]: privacy, account, refund and legal matters only)

*Not on the page: the contact must stay visible, because the payment processor requires one.*

## Pictures to make

1. The watch page with three cameras, one live (hero).
2. An old phone on a shelf, plugged in, recording with the screen off.
3. A laptop with the camera page open.
4. A day's recap.
5. The video folder listing.

## Sources for the claims

Each claim on the page comes from [ARCHITECTURE.md](../ARCHITECTURE.md) (Principles, Limits,
Storage, Home names) or [QA.md](../QA.md). Change a number there, change it here.
