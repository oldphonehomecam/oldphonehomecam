# Old Phone Home Cam

Turn the old Android phones and laptops in your drawer into home security cameras that keep only
what moves. Your video stays in your house, on your own computer.

- **It keeps movement, not hours of an empty room:** full quality while something moves, with the
  10 seconds before it, and a picture a minute otherwise. About 0.5 to 0.9 GB a day per camera.
- **Your video stays home:** one always-on Linux computer (the home computer) keeps it; you watch
  from any phone or computer on your Wi-Fi, live, the day's videos and a recap of each day.
- **Cameras you have:** the Android app (Android 10+, records with the screen off), a laptop or
  PC through the browser, and Wi-Fi cameras and recorders that work with RTSP or ONVIF. [Every device, and how to install it](https://oldphonehomecam.com/install/).
- **Nothing lost when the Wi-Fi drops,** and **recording is never hidden.**

Website: <https://oldphonehomecam.com>

## Set it up

**With an AI coding agent** (Claude Code, Codex and others): open this repository with it and ask
it to set up your home. It follows [AGENTS.md](AGENTS.md), "Setting up a home": it asks you
three questions, installs what's missing, and leaves the owner password to you.

**By hand,** on an always-on Linux computer:

```sh
git clone https://github.com/oldphonehomecam/oldphonehomecam.git
cd oldphonehomecam
./install.sh --check   # what's missing
./install.sh           # asks the home's name, where to keep the video, the owner password
```

**Without building,** on a Raspberry Pi or a small computer: get the ready-made package from the
[releases](https://github.com/oldphonehomecam/oldphonehomecam/releases), unpack it and run its `./install.sh`.

Then open the address it prints on a phone on the same Wi-Fi. Update later with
`git pull && ./install.sh`.

**A second computer** can keep a copy of everything and take over when the first one is off: run
`./install.sh --join` on it.

## How it's built

- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md): principles, parts, limits, and how it works.
- [docs/design/](docs/design/README.md): each screen's spec.
- [docs/QA.md](docs/QA.md) and [docs/QA-SPECS.md](docs/QA-SPECS.md): the test rounds on real
  devices.
- Rust (`crates/`), the web app in Leptos (`web/`), the Android app in Kotlin (`android/`).
  `./check.sh` runs the linters for every file type and the tests
  (its tools: `mise install`; the commit hook: `lefthook install`).

An optional paid service, run by us, adds watching from outside, a copy away from home, and a
home without a computer. It isn't part of this repository; everything here works without it.
Home names (a free secure address for your home's page) use our server unless you turn them off
(`NAMES_SERVER=` empty).

## Contributing

Bug reports and ideas are welcome as [issues](https://github.com/oldphonehomecam/oldphonehomecam/issues).
We don't take pull requests yet: see [CONTRIBUTING.md](CONTRIBUTING.md).

## License

[AGPL-3.0](LICENSE). The privacy policy and terms for our services are in [docs/legal/](docs/legal/).
