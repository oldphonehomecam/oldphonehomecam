# Privacy Policy

Last updated: [DATE]

**In short:**

- With the free services, your video stays on your own computer. My server only gives your
  home a free secure address. For that it keeps a random id and a hash of a secret, never video.
- On the cloud plan, I store your home's video and pictures for you, for up to 180 days,
  within your plan's storage limit. They are yours.
  I don't watch them, sell them, show ads, or train AI on them.
- Stripe handles payments. I never see your card number.
- To see, fix or delete your data, write to [CONTACT EMAIL].

---

## 1. Who I am

Old Phone Home Cam (oldphonehomecam.com) is offered by [ORG LEGAL NAME], in [COUNTRY]. One
person builds and runs it, so these pages speak as "I"; legally, "I" means [ORG LEGAL NAME]. My contact for anything private is **[CONTACT EMAIL]**.

This policy covers my free services (home names, free watching from outside, the website and the
app download), the cloud plan, and the Android app and camera page where they send data to me. It
doesn't cover the software once it runs on your own computer: what it keeps there, I never see.

## 2. Your data and your footage

| Data | Who decides how it's used | My role |
|---|---|---|
| Your account, payments, home names, server logs | Me | Controller |
| Video and pictures stored on the cloud plan | You | Processor: I store them, build your day recaps, and show them to you. Nothing else |
| Video and pictures on your own computer | You | None: I never receive them |

For cloud footage, I follow the processor terms in the [Terms of Use](terms.md), section 6.

## 3. Free homes: home names

The free software keeps your video on your computer. The one thing my server does for a free
home is give it a **home name**: a secure address, so browsers open its page without a warning.

The installer turns home names on. You can turn them off by setting `NAMES_SERVER=` (empty) in your home's settings file. Your
home then works the same, but browsers show a warning on its page, and nothing reaches me.

With home names on, your home asks my server once for a random id. Its page's name then holds
its address on your Wi-Fi, like `192-168-1-5.<id>.home.oldphonehomecam.com`. That kind of
address works only inside a home, and many homes share the same one. Every 60 days, your home
renews its certificate with Let's Encrypt. To prove it owns the name, it gives my server a short
code to show.

What my server gets:

| What | Why | How long |
|---|---|---|
| Your home's random id | To answer for your home's name | Deleted 12 months after its last certificate renewal, or sooner if you ask |
| A one-way hash of your home's secret | So only your home can set its codes | Same as the id |
| The short code for each certificate check | Let's Encrypt reads it | In memory only, removed after the check. Never written to disk |
| The public internet address that asks for a new id, with a count of ids it asked for | To limit new ids to 10 a day per address | In memory only, never written to disk, gone when the server restarts |
| For each name lookup, the network it came from (the first part of the address) | To limit floods of lookups | In memory only, never written to disk, gone when the server restarts |

**Name lookups.** When a browser opens your home's page, a lookup for its name reaches my
server. It carries your home's id and its Wi-Fi address. My server answers and **keeps no record
of it.** The lookup usually comes through your internet provider's or router's DNS service,
which sees it too.

**Public certificate logs.** Every web certificate is listed in public logs. Your home's
certificate is for `*.<id>.home.oldphonehomecam.com`. It shows the random id, but no address
and nothing about you.

**Let's Encrypt.** Your home talks to Let's Encrypt directly, not through me, and sends it no
email address. Let's Encrypt sees your home's public internet address. Its own privacy policy
applies: <https://letsencrypt.org/privacy/>.

### Free watching from outside

If you link one home computer to a free account (`./install.sh link`), my server keeps your email,
login data, monthly traffic total, and your home's name, id, time zone, link-key hash, camera list
and health (the same account and home details listed in section 4). **No video or pictures are
stored on my server:** live video and recordings kept on your home computer pass through my server
to your browser only while you watch.

## 4. The cloud plan

The cloud plan either keeps a copy of your home, or runs your home for you (your cameras send
straight to my server). Either way, my server keeps:

**Your footage** (you decide; I store it for you):

- **video,** recorded while something moves. There's no sound: the apps don't record audio;
- **pictures:** one a minute while nothing moves, and one for each video;
- **video records:** when each video started and ended, and which camera took it;
- **day recaps:** a picture of the day's moments and a video of up to 45 seconds. The daily summary
  email has that picture in it, never the video. You can turn the email off in Settings
  or with the link in it. Deleting a video can't take its picture back from an email already sent;
- **alerts:** alert rules you create for your home, and a 30-day log of alerts that fired. Alert
  emails may include one picture from the event, never video. Deleting a video can't take its
  picture back from an email already sent.

If you keep a copy of your own home, it sends my server the pictures, records and recaps even
when you keep video only at home. That way you can browse your history from anywhere. Full
video comes to my server only if you choose "Server" as a place to keep it. Live view, and
clips kept at home, pass through my server to you and aren't stored.

**Your voice,** when you talk through a camera: what you say, up to 30 seconds at a time, passes
through my server to the camera, which plays it. Neither of them stores it. At home on your own
computer, it doesn't reach me at all.

**Your account and your home** (I decide):

| What | Why |
|---|---|
| Your email address, from Stripe | To make your account and write to you about it |
| Login data: your password as a one-way hash (I can't read it), your two-step login secret if you turn it on, and your sessions | To log you in. Your home computer gets the password hash too, so your owner password works at home when the internet is down |
| Your home's name, time zone, and a hash of its link key | To show your home and let only your home computer link to it |
| Your cameras: ids, names, settings, when each was last seen, whether you approved it | To list and manage them |
| Your home's health: disk space, its addresses on your Wi-Fi, each camera's battery and heat | To show you Health, and to help a phone that's away find its home |
| Your storage choices, approvals waiting for your home, and videos you deleted | To apply them, at home too |
| Your alert rules, notification choices, snoozes, and Android push tokens | To evaluate your rules and deliver alert emails or Android push notifications. Each push token is bound to its login and deleted when you log out or leave a home |
| Failed logins per internet address, in memory only | To slow down password guessing |

**Server logs.** When your home computer links to my server, the log gets your home's id, its
name, and the public internet address it linked from. Errors are logged too. The web server in
front of it keeps no access logs.

## 5. Payments

Stripe takes payments on its own page. I never see or store your card number. Stripe tells me
your name, email, country, your plan, and whether and when you paid. It may show me your card's
brand and last 4 digits. I use this to run your account and keep the tax records the law asks
for. Stripe uses data for its own purposes too, such as fraud checks, under
<https://stripe.com/privacy>.

## 6. The website, the app and support

**The website** sets no cookies and has no ads or trackers. It counts visits with Umami on my
own server, without keeping your internet address, and respects Global Privacy Control and Do
Not Track.

**The cloud web app** sets one cookie, `__Host-hc_session`, to keep you logged in for 30 days. To open
faster, it also keeps what you last saw in your browser's storage on your device: your account's
email and plan, your homes' and cameras' names and settings, and lists of videos and recaps. No
pictures or video. Logging out deletes it, and opening the app deletes what is over 7 days old.
When used in a browser at `app.oldphonehomecam.com`, it counts screen visits with the same
self-hosted Umami (only the screen path—never query strings, links, tokens, or your home or
camera names; never on your home computer or in the Android app; off when Global Privacy Control
or Do Not Track is set).

**Your voice.** When you talk through a camera, what you said goes from your browser to that camera
and plays there. From outside your home it passes through my server. It isn't kept anywhere.

**The camera page** keeps the camera's key, and video not yet sent, in your browser's storage on
your device.

**The Android app** has no analytics, ads or crash reporting. It doesn't ask for the microphone
or your location. It sends video to your home computer, or to my server if I run your home. It
contacts my server only when you choose "I have a cloud account": to log in, watch, manage your
account, receive alerts or add a camera. When you log into a paid cloud account (or a family
account invited to one) on a phone with Google Play Services, the app registers a push token with
my server so Google Firebase Cloud Messaging can wake your phone for alerts. Only minimal text
metadata (home name, rule name, and summary) goes through Firebase—never pictures or video; the
app fetches any alert picture directly from my server over HTTPS. Phones without Google Play
Services skip push registration and receive alerts by email only.

**Support on GitHub is public.** Anyone can read what you write in a GitHub issue, and GitHub's
privacy policy applies. Never post video, pictures, passwords or personal details there. If you
did by mistake, ask me and I'll remove it. For anything private, use [CONTACT EMAIL].

## 7. What I don't do

- I don't sell or share your data for advertising, and I don't show ads.
- I don't use your video or pictures to train AI.
- I don't look at your footage. It's stored on a server I run, so I *can*. I open it only if you ask me
  to (for example, to fix a problem), if the law requires it, or to stop a reported, clear breach
  of the Terms. I look only at what's needed, and I tell you unless the law forbids it.
- I make no automated decisions about you that have legal or similarly significant effects on you.

## 8. Why I use your data

| Use | Legal basis (GDPR Art. 6, LGPD Art. 7) |
|---|---|
| Home names, the cloud plan, storing your footage | Contract |
| Payments and tax records | Contract and legal obligation |
| Limits, logs, stopping abuse | Legitimate interest in a safe, working service |
| Answering you | Legitimate interest, or contract |

You don't have to give me anything. Without an email and a payment I can't run a cloud account.
Without a home name, your home still works, with a browser warning.

## 9. Who else handles data

| Who | What for |
|---|---|
| [HOSTING PROVIDER], [HOSTING COUNTRY] | The server: everything in sections 3 and 4 |
| Stripe (United States) | Payments |
| GitHub (United States) | Code and public support |
| [EMAIL PROVIDER] | Email with you, including the daily summary and alert emails (with a picture) |
| Google Firebase Cloud Messaging (United States) | Waking your Android phone for cloud alerts (minimal text metadata only; never pictures or video) |

I share data with others only if the law requires it, such as a valid court order. When the law
allows, I tell you first. Your home deals with Let's Encrypt directly, not through me.

If I hand over the service, your data goes to the new owner under this policy. I'll tell you
first, and you can delete your account before it moves.

Data that leaves the EU, the UK or Brazil is covered by the safeguards the law allows: an
adequacy decision, the EU-US Data Privacy Framework, or standard contractual clauses.

## 10. How long I keep it

| What | How long |
|---|---|
| Free home name | 12 months after the last renewal, or until you ask |
| Everything a cloud home stores: video, pictures, records, recaps | Up to 180 days, within your plan's storage limit; day recaps, 30 days. Older footage is deleted automatically. When the limit is reached, the oldest footage goes first |
| Notes of deleted videos | 7 days |
| Alert history | 30 days, then deleted automatically |
| Android push tokens | Until you log out, are removed from a home, uninstall the app, or Firebase reports the token invalid |
| Login sessions | 30 days, or until you log out |
| Your cloud account after your subscription ends | Read-only for 30 days, then deleted for good. While it's read-only, nothing is deleted for age |
| Server logs | 14 days |
| Backups | [BACKUP RULE] |
| Payment and tax records | [TAX YEARS] years, as tax law requires |
| Emails with you | 2 years after the last one |

You can delete videos yourself at any time. A delete reaches the cloud, your home and your
cameras.

## 11. Your rights

Everyone gets the same rights, wherever they live. You can ask me to:

- show you the data I have about you, and give you a copy you can take elsewhere;
- correct it;
- delete it;
- stop or limit a use of it, or object to it;
- tell you who I share it with.

Write to **[CONTACT EMAIL]**. For a free home, give its id (in `name.json` in your home's
folder). I may ask you to show the secret next to it, to know the request is yours. For a cloud
account, write from the email Stripe has. I answer within 15 days, and if I can't do something,
I tell you why. Using these rights never costs you anything.

For Brazil's LGPD, I am also the person in charge of data protection (encarregado), at
[CONTACT EMAIL].

You can also complain to your data protection authority, such as your country's authority in
the EU, or the ANPD in Brazil.

## 12. If someone's camera filmed you

The camera's owner controls that footage, not me. If it's on their own computer, I can't reach
it. If it's on the cloud plan, ask the owner first. If you can't, write to [CONTACT EMAIL] with
the home or address and roughly when you were filmed. I'll pass your request to the owner. I
delete footage on the owner's instruction, or on my own when the law requires it or the
recording clearly breaks the Terms (for example, a camera in a bathroom). I won't send you
footage of other people.

## 13. Children

You must be 18 to have a cloud account, and the Android app is for people aged 13 and over. The
service isn't made for young children. If a child has an account, write to me and I'll delete it. Cameras in a home may film children: the camera's owner
is responsible for that footage.

## 14. Security

- Traffic over the internet, and to and from my server, is encrypted (HTTPS).
- On your home Wi-Fi, the Android app sends video to your home computer without encryption.
  Browser cameras use HTTPS. Each camera proves its key on every connection.
- Passwords, session keys, link keys and home-name secrets are stored only as one-way hashes.
- Two-step login is available. Repeated wrong passwords are slowed down, then blocked.
- Only I can log in to the server.
- On your home Wi-Fi, anyone connected can watch your cameras without a login.

If a breach puts your data at risk, I'll tell you and the authorities as the law requires.

## 15. Changes

When I change this policy, I update the date at the top. For important changes, I email cloud
customers at least 30 days ahead. Every past version is public on GitHub.

---

## Open decisions (for the owner; remove before publishing)

1. [ORG LEGAL NAME]: the exact legal name of the organization that publishes the app (decided
   2026-12-15: the enrichreader organization, the same one as on Google Play).
2. [COUNTRY], and whether an EU or UK representative is needed (GDPR Art. 27).
3. [HOSTING PROVIDER] and [HOSTING COUNTRY] (likely Finland, EU); [EMAIL PROVIDER];
   [WEBSITE HOST] for the website, and [WEB LOG DAYS], how long its logs are kept; where the app
   download is actually served (on [WEBSITE HOST], or on my server), and that host's logs.
4. [BACKUP RULE]: are there backups of the server, and how long do they last?
5. [TAX YEARS]: how long payment and tax records must be kept in [COUNTRY].
6. Whether the transfer safeguards in section 9 cover my access from [COUNTRY].
7. [CONTACT EMAIL]: one private address, for privacy requests, account or refund problems that
   can't be public, and legal notices. Not for product support.

*Draft for a lawyer's review. It isn't legal advice.*
