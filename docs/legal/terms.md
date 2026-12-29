# Terms of Use

Last updated: [DATE]

**In short:**

- The software is free and open source under the AGPL-3.0. These terms cover only my services:
  home names, the cloud plan, and the website.
- The cloud plan costs $5 a month per home, and the first month is free. Cancel any time in the
  billing portal.
- You decide where your cameras point. Follow the law and respect the people you film.
- This is not an alarm or emergency service. Don't rely on it for anyone's safety.

---

## 1. Who I am, and what these terms cover

Old Phone Home Cam (oldphonehomecam.com) is offered by [ORG LEGAL NAME], in [COUNTRY]. One
person builds and runs it, so these pages speak as "I"; legally, "I" means [ORG LEGAL NAME]. "You" means the person who uses my services.

These terms cover my services:

- **home names:** the free secure address my server gives each home;
- **watching from outside (free):** linking one home computer to a free account to watch from away
  from home;
- **the cloud plan:** the paid service on my server;
- **the website** and the app download.

Home names, free watching from outside, the website and the app download are **the free services**.

**The code is different.** The home computer software, the Android app, the camera page and the
web app are open source under the **GNU Affero General Public License, version 3 (AGPL-3.0)**.
For the code, only the AGPL applies. These terms add no conditions to it. As the AGPL says, the
code comes with no warranty. If you run it yourself, your video stays on your computer, and
keeping it safe is up to you.

The [Privacy Policy](privacy.md) explains what data I keep and why.

You must be 18 to buy the cloud plan.

## 2. Home names (free)

My server answers name lookups for `home.oldphonehomecam.com`, so each home's page gets a real
certificate and browsers open it without a warning.

- It's free and comes **as it is**. I may change or limit it. If I plan to stop it, I'll give
  60 days' notice on the website and on GitHub when I can. Without it, your home still works, with a
  browser warning.
- Your home gets its certificate from **Let's Encrypt** directly. In doing so it accepts the Let's
  Encrypt Subscriber Agreement, as Let's Encrypt's subscriber, on your behalf
  (<https://letsencrypt.org/repository/>). If you don't accept it, turn home names off.
- Let's Encrypt limits how many certificates it issues, so a new home may have to wait.
- Names point only to addresses inside a home network.

### Watching from outside (free)

You can link **one** home computer to a free account at `app.oldphonehomecam.com` (`./install.sh link`)
to watch your cameras from away from home.

- **Your video stays on your computer.** Nothing is stored on my server; live video and recordings
  pass through my server to your browser only while you watch.
- **Limits:** one linked home per free account, up to **10 GB a month** of streaming traffic, and a
  per-stream live time limit (30 minutes by default).
- It's free and comes **as it is**. I may change or limit it. If I plan to stop it, I'll give
  60 days' notice on the website and on GitHub when I can. Without it, your home still works on your
  home Wi-Fi.

## 3. The cloud plan

### What you get

For **$5 a month per home, including any tax I have to charge**:

- I run your home for you (your cameras send straight to my server, no computer at home), or I
  keep a copy of your own home;
- you watch from anywhere;
- I keep everything your home stores with me (video, pictures and records) **for up to 180 days,
  within your plan's storage limit**; day recaps, 30 days. Older footage is deleted automatically.
  When the limit is reached, the oldest footage goes first.

### Paying

- You pay by card through **Stripe**. I never see your card number.
- **The first month is free**, once per customer. It starts when you sign up. I'll send your
  login within 2 working days.
- Stripe asks for your card at sign-up. **Unless you cancel, Stripe charges $5 when the free
  month ends, then every month on the same day, until you cancel.**
- The payment page and Stripe's confirmation email show the price, the date of the first charge,
  and how to cancel. I'll email you about 7 days before your free month ends.
- Your bank may add its own fees for paying in US dollars.
- One subscription covers one home.

### Cancelling

- Cancel **any time** in the **billing portal** (run by Stripe; every receipt links to it).
- Your plan stays on until the end of the month you've paid for.
- Cancel during the free month, and you pay nothing.

**Withdrawal.** If you're a consumer in the EU or UK, you can withdraw within 14 days of signing
up, and in Brazil within 7 days, without giving a reason. The first month is free, so cancelling
in the billing portal or emailing me in that time costs nothing. You may use the model
withdrawal form at the end of these terms, or just write to [CONTACT EMAIL].

### Refunds

I don't refund part of a month after you cancel. If the service didn't work for you in a month
you paid for, write to me within 30 days and I'll refund that month. Nothing here takes away a
right that consumer law where you live gives you.

### Price changes

I'll email you at least **30 days** before a new price applies to you. It starts at your next
payment after those 30 days. If you don't agree, cancel before then.

### When your subscription ends

Your subscription ends at the end of the paid month after you cancel, or when Stripe stops
retrying a failed payment. Then:

1. Your cloud account becomes **read-only for 30 days**. You can log in, watch and download.
   **Nothing new is kept in the cloud. If I run your home, your cameras stop recording** (see
   section 7).
   While your account is read-only, nothing is deleted for age: you keep what was there when
   your subscription ended.
2. After those 30 days, your account and **all its footage are deleted for good.**
3. **Your home's own folder on your computer is never touched.**

Pay again within the 30 days, and everything comes back as it was.

## 4. Your footage, and the people in it

**You decide where your cameras point, and you're responsible for what they record.** Recording
people is regulated almost everywhere, and the rules differ by country and state. This is the
law, however you run the software. For the cloud plan, it's also a condition of these terms.

- **Tell people.** Tell the people who live with you, and guests, that there are cameras. Put up
  a sign where the law requires one. Where the law requires consent, get it.
- **Workers in your home,** such as nannies, cleaners and carers, often have extra protection.
  You may have to tell them in writing.
- **Never in private places:** bathrooms, changing areas, guests' or workers' bedrooms, or
  anywhere people expect privacy.
- **Neighbours and the street.** Point cameras at your own home. Don't film neighbours' homes or
  public spaces beyond what local law allows. In the EU, a camera that films a public space can
  give you duties under the GDPR.
- **Children.** Cameras may film children. You're responsible for that footage.
- **Requests.** If someone you filmed asks to see or delete their footage, you answer them. I'll
  help if it's on the cloud plan.

**You own your footage.** You allow me to store, copy, send and delete it, only to give you the
cloud plan.

## 5. What you must not do

Don't use home names or the cloud plan to:

- record people in secret, or where recording is illegal;
- stalk, harass, spy on or control anyone, including a partner or family member;
- store or share sexual images of anyone without consent, or any image that sexually exploits a
  child;
- break the law or anyone's rights;
- get into a home, account or camera that isn't yours;
- attack, overload or probe my server or the name service, or use it to amplify attacks;
- get around limits, such as on new names or logins;
- resell the cloud plan, or share one subscription between homes.

If you do, I may suspend or close your account (section 9), and report illegal content where
the law requires it.

## 6. When I store footage for you

On the cloud plan, I store footage for you as your processor (GDPR Art. 28). I promise to:

- act only on your instructions: the settings you choose;
- keep it confidential. I'm the only person with access;
- protect it as the Privacy Policy, section 14, describes;
- use only my hosting provider as a subprocessor, and give you 30 days' notice of any change,
  so you can object or cancel;
- help you answer requests from people you filmed;
- tell you about a breach without undue delay;
- delete everything when your subscription ends, on the timeline in section 3;
- give you the information you need to check all this.

## 7. Not an alarm or emergency service

Old Phone Home Cam records what moves so you can look back. **It is not a security, alarm or
monitoring service.** Nobody watches your cameras, and it calls no one. It sends no alerts today.

**Don't rely on it to keep a person, a pet or your property safe,** and don't use it in place of
someone watching a baby or a person who needs care.

It can miss things: a phone's battery or heat, Android stopping the app, the Wi-Fi, the
internet, your home computer or my server going down, a full disk, a blocked view, or movement
it doesn't detect.

In an emergency, call your local emergency number.

## 8. Availability

I run this alone. I try to keep it working, but **I don't promise any uptime.** My server may be
down for maintenance or problems, sometimes without notice. If I run your home and my server is
down, your cameras may not record, or may lose recordings.

I may change features. If a change takes something important away from the cloud plan, I'll
email you 30 days ahead, and you may cancel. If I stop the cloud plan for good, I'll give you
at least **60 days' notice** so you can download your footage, and refund any month you paid
for and can't use.

Keep your own copy of anything important.

## 9. Ending things

**You** can stop at any time: cancel in the billing portal. To have your account or home name
deleted sooner, write to [CONTACT EMAIL].

**I** may suspend or close your account if you break section 4 or 5 or the law, if your account
puts the service or other people at risk, or if an authority requires it. When I can, I'll warn
you first and give you time to fix it. I won't for a serious breach, such as a camera in a
bathroom or an attack on the server. If I close a paid account without a good reason under
these terms, I'll refund the rest of your paid month. Then section 3, "When your subscription
ends", applies. If I close an account for a serious breach, it isn't read-only: I delete it, or
keep only what the law requires me to keep (for example, for the authorities).

## 10. Warranties and liability

Home names come **as is**. I provide the cloud plan with reasonable care and skill. Beyond that,
as far as the law allows, I don't promise it will work without breaks, record every event, or
fit your purpose.

As far as the law allows:

- I'm not liable for indirect losses, or for something a camera didn't record;
- I'm not liable for theft, break-ins, fire, injury or any event the cameras failed to record or
  prevent;
- I'm not liable for what you record or how you use it;
- my total liability to you in a year is at most what you paid me in the 12 months before the
  claim, or USD 50 if you use only the free services.

**Nothing in these terms limits liability the law doesn't let me limit,** such as for death or
injury caused by my negligence, for fraud, or your rights as a consumer.

## 11. Claims because of your recordings

If someone makes a legal claim against me because you broke section 4 or 5, you agree to cover
my reasonable costs from it, as far as the law allows.

## 12. Changes to these terms

I'll put the new date at the top, and email cloud customers at least **30 days** before a change
that matters. If you don't agree, cancel before it applies. Every past version is public on
GitHub.

## 13. Law and disputes

The law of [COUNTRY] applies, and its courts decide disputes. If you're a consumer, you keep the
protection of the law where you live, and you may go to your local courts. If we disagree,
please write to me first: most problems can be fixed by talking.

## 14. Contact

- **Product questions and bugs:** GitHub issues, at [GITHUB REPO URL]. **Issues are public.**
  Don't post video, pictures, passwords or personal details there.
- **Billing, card, receipts and cancelling:** the billing portal, linked in every receipt.
- **Private matters only:** [CONTACT EMAIL]. Use it for privacy requests, account or refund
  problems that can't be public, and legal notices. It's not for product support.
- **Postal address:** [ORG LEGAL NAME], [POSTAL ADDRESS], [COUNTRY].

## 15. The rest

- If a court finds part of these terms invalid, the rest still applies.
- You may not transfer your account without my OK. I may transfer these terms to someone who
  takes over the service; I'll tell you first, and you may cancel.
- These terms and the Privacy Policy are the whole agreement about my services.

---

## Annex: model withdrawal form

Fill in and send this only if you want to withdraw from the contract (section 3).

> To: [ORG LEGAL NAME], [CONTACT EMAIL]
>
> I withdraw from my contract for the cloud plan.
>
> Signed up on: ______ · Name: ______ · Email used at sign-up: ______ · Date: ______

---

## Open decisions (for the owner; remove before publishing)

1. [ORG LEGAL NAME] and its [POSTAL ADDRESS] (decided 2026-12-15: the enrichreader
   organization, the same one as on Google Play). EU consumer law asks for a geographic address;
   Brazil adds the CNPJ. The tax setup behind "including any tax I have to charge": ask an
   accountant.
2. [COUNTRY]: governing law and courts in section 13, and whether an EU or UK representative is
   needed.
3. Where the app download is actually served (on [WEBSITE HOST], or on my server).
4. [CONTACT EMAIL]: one private address for privacy requests, account or refund problems that
   can't be public, and legal notices. Not for product support.

*Draft for a lawyer's review. It isn't legal advice.*
