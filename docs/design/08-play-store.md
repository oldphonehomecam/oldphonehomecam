# Play Store page

What the Android app's Google Play page says, and the answers for the Play Console forms Google
reviews before publishing. Decided 2026-12-15; entered in the Console 2026-12-16. The checked claims come
from the landing page spec ([07-landing.md](07-landing.md)); change a fact there, change it here.

## Decisions

| What | Decided |
|---|---|
| **Title** | "Old Phone Home Cam - Camera" (Portuguese: "Old Phone Home Cam - Câmera") |
| **Publisher** | The enrichreader organization's Play account. An organization account skips the 12-testers-for-14-days rule for new personal accounts. The legal texts name the same organization ([legal/](../legal/)) |
| **The cloud plan** | Not sold in the first version, nor mentioned in the listing. The app opens for the home Wi-Fi; "I have a cloud account" is a small choice for who has one. Inside the app the web pages say nothing of buying, renewing or upgrading (`util::in_app`): Play limits steering people to another way to pay. Selling through Play billing comes in the second version, with the cloud sign-up |
| **Languages** | English and Portuguese (Brazil) listings. The app itself stays in English |
| **Category** | House & Home |
| **Price** | Free. No ads, no in-app purchases |
| **Review access** | A demo home on our server with a reviewer login, and a short screen recording (also the camera foreground-service video) |
| **Pictures** | Staged, never real people, as on the landing page |

## Listing, English

**Title** (27 of 30): Old Phone Home Cam - Camera

**Short description** (80 max):
Turn an old Android phone into a home security camera that keeps what moves.

**Full description** (4,000 max):

```text
Your old phone is a home camera now.

Old Phone Home Cam turns the Android phone in your drawer into a home security camera. It keeps video only while something moves, with the 10 seconds before it, and a picture a minute the rest of the time. Your video goes to a computer in your own house, not to someone else's cloud.

HOW IT WORKS
1. Set up the home computer: any Linux computer that stays on, like an old laptop or a mini PC. It keeps the video. The setup is free and open source at oldphonehomecam.com, and an AI coding agent can do it for you.
2. Open this app on an old phone, name the camera and press Start. The owner approves it once.
3. Watch from any phone or computer at home: live, the day's videos, and a recap of each day.

IT KEEPS MOVEMENT, NOT HOURS OF AN EMPTY ROOM
• Full quality while something moves, a picture a minute otherwise.
• About 0.5 to 0.9 GB a day per camera, where recording all day takes 5.4 GB.
• Lamps, sunlight and the camera's own brightness changes don't count as movement.

RECORDING IS NEVER HIDDEN
• While it records, a notification stays, with "Stop camera" right there.
• It keeps recording with the screen off.
• If it can't record, it says why: another app is using the camera, the home computer can't be reached, or the phone is too hot.

NOTHING LOST WHEN THE WI-FI DROPS
The phone keeps recording on its own and sends everything when the home computer is back.

WHAT YOU NEED
• Android 10 or later. On the charger it records at full quality; on battery or when hot, at a lower one.
• A Linux computer at home that stays on.
• Your home Wi-Fi.

WHAT IT DOESN'T DO YET
• No alerts and no sound.
• It finds movement, not what moved: a TV in view records like movement.
• The home computer runs on Linux for now.

FREE AND OPEN SOURCE
No ads, and no account to watch at home. The code is open source under the AGPL-3.0: https://github.com/oldphonehomecam/oldphonehomecam

Record only where you're allowed to, and let the people in view know.
```

## Listing, Portuguese (Brazil)

**Title** (27 of 30): Old Phone Home Cam - Câmera

**Short description** (80 max):
Transforme um Android antigo em câmera de segurança que grava o que se move.

**Full description:**

```text
Seu celular antigo agora é uma câmera para a sua casa.

O Old Phone Home Cam transforma aquele Android esquecido na gaveta em uma câmera de segurança. Ele grava vídeo só enquanto algo se move, com os 10 segundos de antes, e uma foto por minuto no resto do tempo. Seus vídeos vão para um computador dentro da sua casa, não para a nuvem de outra pessoa.

COMO FUNCIONA
1. Prepare o computador da casa: qualquer computador Linux que fique ligado, como um notebook antigo ou um mini PC. É ele que guarda os vídeos. A instalação é gratuita e de código aberto em oldphonehomecam.com, e um agente de programação com IA pode fazer isso por você.
2. Abra este app em um celular antigo, dê um nome à câmera e toque em Start. O dono aprova uma vez.
3. Assista de qualquer celular ou computador em casa: ao vivo, os vídeos do dia e um resumo de cada dia.

GRAVA O MOVIMENTO, NÃO HORAS DE UMA SALA VAZIA
• Qualidade total enquanto algo se move, uma foto por minuto no resto do tempo.
• Cerca de 0,5 a 0,9 GB por dia por câmera, enquanto gravar o dia todo ocupa 5,4 GB.
• Lâmpadas, sol e os ajustes de brilho da própria câmera não contam como movimento.

A GRAVAÇÃO NUNCA FICA ESCONDIDA
• Enquanto grava, uma notificação fica visível, com "Stop camera" ali mesmo.
• Continua gravando com a tela apagada.
• Se não conseguir gravar, ele diz o motivo: outro app está usando a câmera, o computador da casa não responde ou o celular está quente demais.

NADA SE PERDE QUANDO O WI-FI CAI
O celular continua gravando sozinho e envia tudo quando o computador da casa volta.

O QUE VOCÊ PRECISA
• Android 10 ou mais novo. Na tomada grava em qualidade total; na bateria ou quente, em qualidade menor.
• Um computador Linux em casa que fique ligado.
• O Wi-Fi da sua casa.

O QUE ELE AINDA NÃO FAZ
• Sem alertas e sem som.
• Ele detecta movimento, não o que se moveu: uma TV à vista grava como movimento.
• O computador da casa funciona só com Linux por enquanto.
• O app está em inglês.

GRATUITO E DE CÓDIGO ABERTO
Sem anúncios e sem conta para assistir em casa. O código é aberto, sob a licença AGPL-3.0: https://github.com/oldphonehomecam/oldphonehomecam

Grave só onde for permitido e avise as pessoas que aparecem na imagem.
```

## Store details

- **Category:** House & Home. **Tags:** security camera, home camera, webcam. Not "baby
  monitor": it has no sound or alerts, so it isn't built for that.
- **Contact:** <contact@oldphonehomecam.com> (Play shows it publicly; also the content rating's contact); website
  <https://oldphonehomecam.com>; privacy policy <https://oldphonehomecam.com/privacy> (from
  [legal/privacy.md](../legal/privacy.md), naming the organization).
- **Price:** free; contains ads: no; in-app purchases: no.

## Graphics

| Asset | Size | Content |
|---|---|---|
| Icon | 512×512 PNG | The app's icon (`android/app/src/main/res/mipmap-*`), redrawn at 512 |
| Feature graphic | 1024×500 | An old phone on a shelf, recording, with "Your old phone is a home camera now." |
| Phone screenshots (2–8; we make 6) | 9:16, 1080×1920 or larger | Each with a one-line caption on top (EN and PT): |

1. **Aim it before you start:** the off screen with the picture and "Start camera".
2. **It keeps what moves:** recording, the "● Recording" badge.
3. **Never hidden:** the notification with "Stop camera".
4. **Screen off, still recording:** the phone dark, notification shade open.
5. **Every camera on one page:** the watch page on another phone, three cameras.
6. **A day in 10 seconds:** a camera's page with the day summary playing.

Optional: 7-inch and 10-inch tablet screenshots (the app turns to any side). A promo video on
YouTube can be the review video below.

## Console forms (drafted answers)

**App access** ("Sign in details"; at most 500 characters there):

1. Camera tab: allow the camera, tap "I have a cloud account", then "Use a custom server".
2. Server address <https://demo.oldphonehomecam.com>, owner password: the reviewer password (in the
   Console, never in the repo), then "Sign in & pair".
3. Type a camera name, tap "Start camera", allow notifications.
4. It records, also with the screen off. "Stop camera" is in the app and in the notification.
5. Watch tab: the camera and its videos.

**Ads:** no.

**Content rating (IARC):** no violence, sex, language, drugs or gambling; no sharing with
strangers (video is seen only by the home's own people); no location sharing; no purchases.
Expected: Everyone / PEGI 3 / Livre.

**Target audience:** 13 and over (decided 2026-12-24). No children under 13, so the Families policy
doesn't apply. The cloud account itself is for adults, as the terms say.

**Trader status (EU):** yes. The account is a business's, and a paid cloud plan is on the website.

**Data safety** (changed 2026-12-24: cloud homes send video to our server):

| Question | Answer, from the code |
|---|---|
| Data types | Photos, videos, email address, device or other IDs. All collected, none shared |
| When | Only for a home on a cloud account. A home on its own computer sends us nothing of these |
| Purpose | App functionality; the email address also for account management |
| Optional or required | Optional: the person chooses a cloud account |
| Processed only in passing | No, it's stored |
| Encrypted in transit | Yes: what reaches our server goes over HTTPS only |
| Accounts | Not made in the app. Log-in with one made outside it, through a service subscription |
| Users can ask for deletion | Yes; the link is the privacy page |
| Analytics, crash reports, ads | None |

**Foreground service, camera:**

- *What it does:* the app is a home security camera. The camera service records while the
  screen is off, keeping video when something moves and a picture a minute, and sends it to the
  user's home computer.
- *What breaks if it's stopped:* the camera stops recording; the home loses that camera's video.
- *User-visible:* a notification for the whole time it records, with "Stop camera"; it starts
  only when the user taps "Start camera" (and after a reboot, only if it was on).
- *Video:* the review video: Start, the notification, the screen turned off, the recording seen
  on the watch page, Stop.

**Permissions** (from `AndroidManifest.xml`): camera, internet, foreground service (camera),
notifications, wake lock, Wi-Fi state, start at boot. No battery-optimization permission (Play
restricts it): the app opens Android's battery list instead. No microphone, no location, no storage.

## Release

- App id **`com.oldphonehomecam.app`** (permanent once uploaded; the code's package stays `app.homecam`).
- An Android App Bundle (AAB, `./gradlew bundleRelease`) for arm64-v8a, armeabi-v7a and x86_64,
  Play App Signing, our own upload key (kept off the repo; see android/README.md).
- versionCode from 1; versionName from 0.1; target SDK 36, min SDK 29 (already set).
- Internal testing first: 0.6 published there 2026-12-24, for the owner. Then production, after the
  owner's yes.

## Before submitting

- [x] **The app's label:** `homecam` → "Old Phone Home Cam" in `AndroidManifest.xml`, and in
      every sentence that names the app (`Words.kt`, `MainActivity.kt`: "homecam starts again by
      itself", "Let homecam run in the background", "the homecam server", etc.).
- [x] **Battery permission:** `REQUEST_IGNORE_BATTERY_OPTIMIZATIONS` is restricted on Play. Drop
      it, and open Android's battery list with `ACTION_IGNORE_BATTERY_OPTIMIZATION_SETTINGS`
      (no permission needed), with words that tell the user what to pick.
- [x] **Encrypted in transit:** the app sends over the home's secure address (HTTPS, served on
      8767) when the home has a home name, so Data safety can say yes.
- [x] **No plans in the app:** no plan to buy and no price, in the app or in the web pages it shows.
      Keep it that way until Play billing is in.
- [x] **The demo home:** its own server, demo.oldphonehomecam.com, whose one owner password is the
      reviewer password, and a demo home linked to it at demo-home.oldphonehomecam.com, which the
      camera reaches from anywhere once the server approved it. Nothing of the real homes is
      there.
- [x] **The privacy policy online** at oldphonehomecam.com/privacy, with the organization's
      name filled in.
- [x] **The public repo:** <https://github.com/oldphonehomecam/oldphonehomecam>.
