# AGENTS.md

Old Phone Home Cam (code name homecam) turns old phones and laptops into home cameras that keep
only what moves. One always-on Linux computer is **the home computer**: it keeps the video and
serves the page the family opens. There are two kinds of jobs here; find yours.

- **Someone asked you to set up their home** (install it, "make my house setup", "follow the
  setup"): read [Setting up a home](#setting-up-a-home). Follow it in order.
- **You're changing the code:** read [Working on the code](#working-on-the-code).

---

## Setting up a home

You install the home computer on the machine you're running on. The person can't see your shell
and you can't type their passwords, so: ask what you need once, run everything else yourself,
and hand them the few commands that need them. Speak plainly; they may not be a developer.

### Rules

- **Never ask for, read, or set the owner password.** The person sets it in their own terminal
  (step 5). If they paste it to you anyway, don't use it, and tell them to choose another.
- **Never run `sudo` yourself.** When a step needs it, give the person the one command and wait
  until they say it's done.
- Install as the person's normal user, never as root. Touch nothing outside this checkout, the
  person's `~/.config/homecam`, `~/.config/systemd/user`, `~/.cargo`, `~/.rustup` and the video
  folder.
- Don't open ports on their router, and don't change other services.

### 1. Check the machine

```sh
uname -sm                            # Linux, x86_64 or aarch64
getconf LONG_BIT                     # 64 (a 64-bit Raspberry Pi can run a 32-bit system)
systemctl --user is-system-running   # anything but "offline": systemd user services work
df -h ~                              # free space for the video
```

- Not Linux: stop. Tell the person the home computer runs on Linux for now.
- No systemd user services (`systemctl` not found, or "offline": some containers, WSL without
  systemd): install.sh notices and sets up without them, but then nothing starts the home after a
  reboot; tell the person. Right after step 4, start it yourself, and again after each reboot:

  ```sh
  nohup bin/homecamd computer >~/.config/homecam/computer.log 2>&1 &
  nohup bin/homecamd recaps >~/.config/homecam/recaps.log 2>&1 &
  ```

  In step 6, read those logs instead of `systemctl` and `journalctl`.
- The video needs about **0.5 to 0.9 GB a day per camera**. It deletes the oldest video when
  free space falls below the larger of 10% of the disk and 20 GB, so it never fills the disk.
- It should be a computer that stays on: an old laptop or a mini PC. It runs in 1 GB of memory,
  but building it wants about 2 GB (or swap); a ready-made package needs no building (see
  [A ready-made package](#a-ready-made-package)).
- **A Raspberry Pi** needs the 64-bit system. Keep the video on a USB disk: the home leaves 20 GB of
  its disk free, so a 32 GB card holds almost nothing, and cards wear out. It was tried on an emulated
  Pi, not on a real one yet: say so.

### 2. Ask the person, all at once

1. **The home's name**, as the family will see it. Default: "Home".
2. **Where to keep the video.** Default: `~/Videos/homecam`. A bigger disk or a mounted drive is
   fine; it must stay mounted.
3. **This computer's own webcam as a camera too?** Only if it has one (`ls /dev/video0`, or on a
   Raspberry Pi with its own camera, `rpicam-hello --list-cameras`); it then
   records whenever the computer is on. Default: no. If yes, its name, like "Office".

Don't ask for the password here: step 5.

### 3. The tools

```sh
./install.sh --check
```

It lists what's missing; exit 0 means all there. In this order:

1. **System packages first: the person runs it.** Rust's installer needs `curl` and a C
   compiler, and without curl it fails silently. `ffmpeg` makes the recaps and reads a webcam. Pick
   their distribution (`cat /etc/os-release`):

   | Distribution | Command |
   |---|---|
   | Debian, Ubuntu, Raspberry Pi OS, Mint | `sudo apt update && sudo apt install -y build-essential pkg-config git curl gzip brotli binaryen ffmpeg` |
   | Fedora | `sudo dnf install -y https://mirrors.rpmfusion.org/free/fedora/rpmfusion-free-release-$(rpm -E %fedora).noarch.rpm && sudo dnf install -y --allowerasing gcc make pkgconf-pkg-config git curl gzip brotli binaryen ffmpeg` (Fedora's own ffmpeg can't make H.264; RPM Fusion's can) |
   | Arch, Manjaro, Omarchy | `sudo pacman -S --needed base-devel git curl gzip brotli binaryen ffmpeg` |

   Skip it if `--check` lists none of: a C compiler, git, wasm-opt, gzip, ffmpeg.
2. **Rust**, if missing: `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal`.
   Then check it worked: `~/.cargo/bin/rustup --version`. New login shells find it by
   themselves; in a shell that's already open, `export PATH="$HOME/.cargo/bin:$PATH"`.
3. **The wasm target:** `rustup target add wasm32-unknown-unknown`.
4. **wasm-bindgen:** the exact `cargo install wasm-bindgen-cli --version …` line `--check`
   prints, plus `--locked` (it compiles for a minute or more).

If their distribution's `binaryen` is too old for `wasm-opt` (the build fails on its flags), get
a current release from github.com/WebAssembly/binaryen/releases into `~/.local/bin`.

### 4. Install

```sh
./install.sh --name "Home" --store ~/Videos/homecam --webcam no
```

Use their answers (`--webcam "Office"` for a webcam). It builds everything (10 to 30 minutes the
first time on a small computer; give the command a long timeout or run it in the background),
starts the home as user services, and prints the home's address.

- **"Port … is in use":** another program has 8766 or 8767. Run it again with
  `HTTP_ADDR=0.0.0.0:8866 HTTPS_ADDR=0.0.0.0:8867 ./install.sh --name …`.
- **A "The firewall" section** in the output: ufw is on and would keep phones out. Give the
  person the command it prints (it opens the ports to their own network only), and wait.

### 5. The owner password: the person

Tell the person, in these words or close:

> Last step, and it's yours: the owner password. It approves new cameras and changes settings.
> Open a terminal on this computer and run:
>
> `<this checkout>/install.sh password`
>
> It asks twice and hides what you type. Keep it somewhere safe. Tell me when it's done.

Until it's set, any device on the Wi-Fi can join as a camera without approval: don't skip it.
Check that it was set: `curl -s http://127.0.0.1:8766/api/me` shows `"no_owner":false`.

### 6. Check, then hand over

```sh
systemctl --user is-active homecam-computer homecam-recaps.timer   # active, active
curl -s http://127.0.0.1:8766/api/status                  # answers
journalctl --user -u homecam-computer -n 20 --no-pager       # no errors
```

Within a minute the log says `this home's name is *.<id>.home.oldphonehomecam.com`: the page has
a secure address, and browser cameras get no warning. If not, it still works; browsers then warn
once on the camera page.

Then tell the person what to do next:

1. On a phone or laptop on the same Wi-Fi, open the address install.sh printed
   (`http://<this computer's address>:8766/`).
2. **To watch:** "Watch", then "Owner log in" with the owner password.
3. **To add a camera:** on the old Android phone, install the app (Google Play: "Old Phone Home Cam - Camera", or
   the APK from oldphonehomecam.com), or on any laptop open the same address and choose "Use this device as a
   camera". Name it, press Start, then approve it on the watch page.
4. Keep this computer on and plugged in; the cameras keep recording through Wi-Fi drops and send
   it all when it's back.

### A second computer, as a spare

If they have another always-on Linux computer, it can keep a copy of everything and take over when
this one is off. On that computer, same Wi-Fi, after steps 1 to 3 there:

```sh
./install.sh --join --store ~/Videos/homecam
```

The main one must be on, up to date (`git pull && ./install.sh`) and have its owner password (step 5). Give
the person the code it prints: the home's page says that computer wants to join, and they let it in
if the codes match. Never approve it for them.

- **"No home found":** the main computer is off or older, or a firewall blocks UDP port 5353.
- **It was turned away or taken out,** and should ask again: `./install.sh --join` once more.

### A ready-made package

The [releases](https://github.com/oldphonehomecam/oldphonehomecam/releases) have the programs built:
`oldphonehomecam-linux-arm64.tar.gz` (a Raspberry Pi) and `-x86_64.tar.gz` (a PC). Use it on a
Raspberry Pi, and on any computer with less than 2 GB of memory. It runs on Raspberry Pi OS and Debian 12
or later, and Ubuntu 24.04 or later.

Unpacked, it has the same `install.sh`, which then builds nothing and needs only `ffmpeg`: skip the rest
of step 3, and go on from step 4. Check the download against the release's `SHA256SUMS`. To update, unpack
the new one over the old one and run `./install.sh`. `bin/package` makes them.

### Later

- **Update:** `git pull && ./install.sh` (asks nothing; restarts what runs).
- **Change the owner password:** the person runs `./install.sh password`.
- **Stop it:** `systemctl --user stop homecam-computer homecam-recaps.timer homecam-camera`.
- **Phones can't reach the page:** the firewall (step 4), the phone on a guest Wi-Fi, or a router
  that keeps devices apart ("AP isolation"): the person turns that off in the router.

---

## Working on the code

- The base is [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md): principles, parts, limits. Each
  screen's spec is in [docs/design/](docs/design/README.md).
- Rust workspace (`crates/`), the web app in Leptos (`web/`, built by `web/build.sh`), the
  Android app in Kotlin (`android/`).
- Before a commit: `./check.sh` must say "all good": linters for every file type, at most 100 lines
  of code a file and 120 characters a line, the words of [docs/DICTIONARY.md](docs/DICTIONARY.md), who may use whom, the tests.
  Its tools come from `mise.toml` (`mise install`); `lefthook install` turns on the commit hook.
  A rare exception to a lint is marked where it is (`#[allow]`, `@Suppress`), with its reason next to it.
  A longer file is the owner's to approve (`tools/rules/size.toml`); `tools/allow/size.txt` holds the ones
  still to split, and only shrinks.
- Where new code goes: ARCHITECTURE's [Layers](docs/ARCHITECTURE.md#layers).
- Words people see follow [docs/design/SYSTEM.md](docs/design/SYSTEM.md) §11: plain sentences,
  "home computer", "picture", "video".
