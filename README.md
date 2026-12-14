<div align="center">
  <img src="ui/icon.png" width="96" alt="Waifu Prompter">
  <h1>Waifu Prompter</h1>
  <p>v1.0.0 · Linux and web</p>
  <p>A local, JSON-driven prompt editor for anime characters and scenes.</p>
  <p><a href="https://waifu-prompter.onrender.com">Open web app</a> · <a href="https://github.com/novasploit666/waifu-prompter/releases">Downloads</a> · <a href="https://github.com/novasploit666/waifu-prompter/issues">Issues</a></p>
</div>

## Overview

Waifu Prompter builds editable image prompts from configurable character attributes. Use it alongside your preferred image generator, either as a small Linux desktop window or in a browser. It generates text, not images, and requires no account or API key.

## Features

- 35 starter dropdowns, searchable options and collapsible categories.
- Positive and negative prompts, randomization, field locks and outfit conflict handling.
- Custom JSON datasets with import, export, editing, backups and recovery.
- Character presets and prompt history.
- Light and dark themes, compact mode and adjustable desktop opacity.
- Responsive desktop and web layouts with one, two or three columns.
- Built-in usage guide and six reusable AI prompts for creating and editing datasets.

## Fedora Linux

### Option 1: AppImage

Download the x86_64 AppImage from [GitHub Releases](https://github.com/novasploit666/waifu-prompter/releases). Release assets appear there once published.

```bash
chmod +x Waifu-Prompter-1.0.0-x86_64.AppImage
./Waifu-Prompter-1.0.0-x86_64.AppImage
```

If FUSE is unavailable, try `--appimage-extract-and-run`. If the release includes `SHA256SUMS`, verify the download with `sha256sum -c SHA256SUMS` in the download directory.

### Option 2: Run from source

Install the development dependencies:

```bash
sudo dnf install gcc gcc-c++ make pkgconf-pkg-config webkit2gtk4.1-devel openssl-devel curl wget file libappindicator-gtk3-devel librsvg2-devel nodejs npm git
```

Install stable Rust using [rustup](https://rustup.rs/) and use Node.js 22. See the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for distribution-specific dependencies.

```bash
source "$HOME/.cargo/env"
git clone https://github.com/novasploit666/waifu-prompter.git
cd waifu-prompter
npm ci
npm run dev
```

Build an AppImage locally:

```bash
npm run build -- --bundles appimage
```

Output: `src-tauri/target/release/bundle/appimage/`.

### Compatibility

Fedora x86_64 with KDE Wayland is the primary desktop target. Other Linux distributions and X11 are not independently certified. Windows and macOS native builds are not provided. The web version is intended for desktop and mobile browsers.

## Web version

Open [waifu-prompter.onrender.com](https://waifu-prompter.onrender.com). The website can be installed as a PWA in supported browsers and used offline after its assets have been cached successfully.

To serve it locally:

```bash
npm run sync:data
python3 -m http.server 8080 --directory ui
```

Open [localhost:8080](http://localhost:8080).

## Usage and storage

Select attributes, generate a prompt and copy it into an image generator. Use **Data** to import, edit and save JSON datasets, **Characters** for presets and history, and **?** for the manual and prompt library.

Desktop datasets normally live in `~/.config/com.waifuprompter.app/`. Web datasets and backups use IndexedDB; presets and history also use IndexedDB, while selections and appearance preferences use localStorage. Browser storage is specific to the site and browser profile. There is no automatic device synchronization. Export important datasets and presets before clearing site data.

See [Usage](docs/USAGE.md) and [AI dataset prompts](PROMPT.md).

## Development

Tauri 2, Rust, vanilla HTML/CSS/JavaScript, Node.js and IndexedDB.

```bash
npm test
npm run sync:data
cargo check --locked --manifest-path src-tauri/Cargo.toml
```

```text
waifu-prompter/
├── .github/       # CI, build and release workflows
├── docs/          # Usage, architecture and release guide
├── scripts/       # Dataset and help synchronization
├── src-tauri/     # Native backend and application icons
├── tests/         # Engine and help tests
├── ui/            # Shared desktop and web frontend
│   ├── css/
│   ├── icons/
│   ├── js/        # Engine, UI, help and storage adapters
│   ├── data.json
│   ├── index.html
│   ├── manifest.webmanifest
│   └── sw.js
├── data.json      # Starter dataset source
├── PROMPT.md
├── package.json
└── LICENSE
```

Edit the root `data.json` or help source documents and run `npm run sync:data` to regenerate frontend assets.

[Architecture](docs/ARCHITECTURE.md) · [Contributing](CONTRIBUTING.md) · [Changelog](CHANGELOG.md) · [Release guide](docs/RELEASING.md)

## Reporting issues

Open a [GitHub issue](https://github.com/novasploit666/waifu-prompter/issues/new/choose) with reproduction steps, expected and actual behaviour, OS or browser version, and relevant logs. Remove private datasets and credentials from attachments.

## Author and license

Created and maintained by [novasploit666](https://github.com/novasploit666). Licensed under the [MIT License](LICENSE).
