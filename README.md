<div align="center">
  <img src="ui/icon.png" width="96" alt="Waifu Prompter icon">

  <h1>Waifu Prompter · v1.0.0</h1>
  <p><strong>Design characters. Build prompts. Stay in control.</strong></p>
  <p>Offline-first, JSON-driven character prompt builder for Linux and the web.</p>

  ![Status](https://img.shields.io/badge/status-under%20development-orange?style=flat-square)
  ![Tauri](https://img.shields.io/badge/Tauri-2-24C8DB?style=flat-square&logo=tauri)
  ![Rust](https://img.shields.io/badge/Rust-native-black?style=flat-square&logo=rust)
  ![License](https://img.shields.io/badge/license-MIT-blue?style=flat-square)

  [Releases](https://github.com/novasploit666/waifu-prompter/releases) · [Web app](https://novasploit666.github.io/waifu-prompter/) · [Report a bug](https://github.com/novasploit666/waifu-prompter/issues/new/choose)
</div>

> [!IMPORTANT]
> v1.0.0 is the target stable release, not a published release claim. Native, mobile and offline runtime verification is still pending. The web link becomes usable after Pages deployment.

## Overview

Waifu Prompter turns structured character attributes into editable prompts for your preferred image generator. It is designed as a compact companion window on Linux and a responsive browser application on phones and desktops. It assembles text locally; it does not generate images, require an API key or upload datasets to a server.

## Features

| Character creation | Data and workflow |
| --- | --- |
| 35 configurable starter dropdowns | Multiple JSON datasets and editor |
| Positive and optional negative prompts | Import, export, backups and recovery |
| Searchable options and collapsible categories | Character presets with JSON transfer |
| Randomization with characteristic locks | Prompt history (up to 100 entries) |
| Outfit conflict handling | Light/dark themes and compact mode |
| Copy and edit generated prompts | Desktop transparency and responsive PWA |

These features are implemented in source; see [testing status](DEBUGGING.md) for outstanding verification.

## Download & use on Fedora Linux

### Option 1 — AppImage (recommended for the stable release)

[**Download AppImage / View releases**](https://github.com/novasploit666/waifu-prompter/releases)

<!-- RELEASE MAINTAINER: Replace the link destination above with the exact uploaded v1.0.0 AppImage asset URL when published. Do not link to a nonexistent asset. -->

After downloading the x86_64 AppImage, open a terminal in the download directory:

```bash
chmod +x Waifu-Prompter-1.0.0-x86_64.AppImage
./Waifu-Prompter-1.0.0-x86_64.AppImage
```

Use the actual downloaded filename if different. If FUSE is missing, install `sudo dnf install fuse-libs` or try `./Waifu-Prompter-1.0.0-x86_64.AppImage --appimage-extract-and-run`. AppImage compatibility must be tested on the target distro. When available, download `SHA256SUMS` alongside the AppImage and run `sha256sum -c SHA256SUMS` before execution.

### Option 2 — Run from source

Install Fedora development prerequisites:

```bash
sudo dnf install gcc gcc-c++ make pkgconf-pkg-config webkit2gtk4.1-devel openssl-devel curl wget file libappindicator-gtk3-devel librsvg2-devel nodejs npm git
```

Install stable Rust via [rustup](https://rustup.rs/) and use Node.js 22 (the CI baseline). See [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) if package names differ on your Fedora release.

```bash
source "$HOME/.cargo/env"
git clone https://github.com/novasploit666/waifu-prompter.git
cd waifu-prompter
npm ci
npm run dev
```

Build your own AppImage:

```bash
npm run build -- --bundles appimage
```

Output: `src-tauri/target/release/bundle/appimage/`.

### Compatibility

| Platform | Status |
| --- | --- |
| Fedora Linux x86_64 / KDE Wayland | Primary target; native regression testing pending |
| Linux X11 / other distributions | Intended; not certified |
| Desktop browsers / Android / iOS | Responsive web target; runtime testing pending |
| Windows / macOS native | Not currently supported or tested |

On KDE Wayland, use the window title bar menu → More Actions → Keep Above Others to keep the app on top (the app has no Pin button). Transparency is not equivalent to compositor blur; native KWin blur remains pending.

## Web & mobile

[Open the web app](https://novasploit666.github.io/waifu-prompter/) after deployment. Supported browsers can install it as a PWA. Offline use requires an initial successful online cache installation. Browser data is local to the origin/device; there is no automatic desktop-to-phone synchronization.

For local development:

```bash
npm run sync:data
python3 -m http.server 8080 --directory ui
```

Open http://localhost:8080. HTTPS is required for service workers outside trusted localhost contexts.

## Quick start

Choose characteristics, generate a prompt and copy it into your preferred image generator. Lock identity fields before randomizing. Use **Characters** to save presets or retrieve prompt history, and **Data** to manage datasets. Export important datasets and presets before clearing browser storage or changing installations.

## Development

**Stack:** Tauri 2 · Rust 2021 · Vanilla HTML/CSS/ES modules · Node.js test runner · IndexedDB · localStorage · GitHub Actions.

```bash
npm test
npm run sync:data
cargo check --locked --manifest-path src-tauri/Cargo.toml
```

### Project tree

```text
waifu-prompter/
├── .github/             # CI, Pages, release and issue templates
├── docs/                # Architecture and release instructions
├── scripts/             # Default dataset synchronization
├── tests/               # Shared engine regression tests
├── src-tauri/           # Rust backend, native config and icons
├── ui/
│   ├── index.html
│   ├── css/style.css
│   ├── js/
│   │   ├── app.mjs
│   │   ├── engine.mjs
│   │   ├── components.mjs
│   │   ├── datasets.mjs
│   │   └── adapters/    # Desktop and browser storage
│   ├── data.json        # Generated web defaults
│   ├── icons/
│   ├── manifest.webmanifest
│   └── sw.js
├── data.json            # Canonical starter dataset
├── package.json
├── CHANGELOG.md
├── DEBUGGING.md
├── ROADMAP.md
└── LICENSE
```

Edit root `data.json`, then synchronize the generated web asset. Native datasets normally live in `~/.config/com.waifuprompter.app/` (XDG settings may change this). Browser datasets use IndexedDB; preferences, presets and history use localStorage. Backups are not a substitute for independent exports.

Read [Architecture](docs/ARCHITECTURE.md), [Contributing](CONTRIBUTING.md), [Roadmap](ROADMAP.md), [Changelog](CHANGELOG.md) and [Release guide](docs/RELEASING.md).

## Reporting issues

Open a [GitHub issue](https://github.com/novasploit666/waifu-prompter/issues/new/choose) with OS/version, desktop session (Wayland/X11), execution mode, reproduction steps, expected/actual behaviour and relevant sanitized logs. For browser issues include browser/version and viewport. Do not attach private prompts, datasets or credentials.

## Author & license

Created and maintained by **[novasploit666](https://github.com/novasploit666)**.

Released under the [MIT License](LICENSE). Copyright © 2026 novasploit666.

<div align="center"><sub>Built for creative control, without mandatory cloud dependencies.</sub></div>

### In-app help

Use **?** for the offline usage manual, six AI dataset prompts and image-generation practices. Both desktop and web use 1/2/3 columns at 600/1024px breakpoints. The website has automatic glass styling; desktop opacity remains adjustable. See [usage manual](docs/USAGE.md). `npm run sync:data` also regenerates the help content from `PROMPT.md` and the manual.
