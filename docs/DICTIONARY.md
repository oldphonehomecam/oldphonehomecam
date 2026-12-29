# Dictionary

One word for one thing, in every layer: Rust, Kotlin, CSS, database columns, messages, API paths,
settings, docs and the text people read. `./check.sh rules` refuses the replaced words
([dictionary.toml](dictionary.toml)). A new thing gets its word here first.

## Places and people

| Word | What it is | Never |
|---|---|---|
| **Home** | One place with cameras. It has an id, a name and a time zone. | site, house |
| **Account** | A person's login on the cloud, with an email and a plan. | user, uid |
| **Owner** | Whoever may change a home: approve cameras, delete, choose what is kept. | admin |
| **Viewer** | Someone watching, and their open page. | watcher |
| **Plan** | What an account pays for: how many homes, how much video. | tier, package |

## Machines and programs

| Word | What it is | Never |
|---|---|---|
| **Computer** | A home computer: it takes in the cameras' recordings, keeps them and shows them at home. One is the **main** computer, the others are **spares** with a copy. The one working now is **in charge**. | agent, peer, leader |
| **Cloud** | Our online service. "Server" only for the technical thing: a program that answers requests. | remote, hosted |
| **Linked home** | A home with a computer that sends a copy to the cloud. | |
| **Cloud home** | A home without a computer: its cameras record straight to the cloud. | hosted home |
| **Camera** | Anything that records for a home: a phone, a browser, a webcam, a Wi-Fi camera. | cam |
| **Wi-Fi camera** | A ready-made camera on the home's network; a computer records it. | IP camera |
| **Device** | A browser or phone that logs in. A camera is never called a device. | |

## What is recorded

| Word | What it is | Never |
|---|---|---|
| **Movement** | What the detector finds in the picture. A change of the light alone is not movement. | motion event |
| **Recording** | One stretch of movement: its times, picture and video. On screen people read "video". | period, clip, event |
| **Video** | The moving pictures of a recording, or of a recap. | clip |
| **Piece** | One stored file: the start of a video, two seconds of it, a picture, a recording's record. Named by the SHA-256 of its bytes. | blob |
| **Picture** | The best image of a recording. | thumb, snapshot |
| **Still** | The image a camera takes once a minute between recordings. | |
| **Sighting** | Something recognised in a picture: a person, a pet, a bird or a vehicle, and where. | |
| **Recognition** | All sightings in one picture, and the model that looked. | look |
| **Day recap** | A home's day on one page: its best moments, each camera's day, a video. | digest, summary |
| **Camera recap** | One camera's day inside a day recap. | camera day |
| **Moment** | One scene of a day recap. | |

## Keeping and sending

| Word | What it is | Never |
|---|---|---|
| **Store** | The folder with the pieces, and its index. | |
| **Index** | The database that knows which pieces are in a store. | |
| **Outbox** | The pieces a camera or computer still has to send. | uplink, queue |
| **Retention** | Where video is kept, and for how long. | keep, hold |
| **Floor** | The free space a disk must keep; below it the oldest video goes. | |

## Getting in

| Word | What it is | Never |
|---|---|---|
| **Join** | A camera or a spare computer asks to be part of a home. | enroll |
| **Approve** | The owner lets it in. | admit, accept |
| **Pair** | A camera gets in with a QR code instead, already approved. | |
| **Login** | A signed-in device. It lasts days. | session |
| **Connection** | An open socket between two programs. It ends when the line drops. | session |
| **Passkey** | A login with the device's own lock instead of a password. | |
| **Home name** | The free address of a home's page, `name.home.oldphonehomecam.com`. | |

## Pictures

| Word | What it is | Never |
|---|---|---|
| **Orientation** | How a camera is mounted: up, down, on its left or right side. | stand |
| **Live** | What a camera sees now. | stream |
| **Viewfinder** | A camera's own picture on its page, before and while it records. | preview pane |
| **Talk** | The owner's voice, played on a camera. | |

Names of other people's standards stay as they are: `User-Agent`, WebAuthn's `user`, `SameSite`,
CSS `clip-path`, MP4's boxes.
