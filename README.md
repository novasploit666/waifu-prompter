<div align="center">
  <img src="ui/icon.png" width="96" alt="Waifu Prompter icon">
  <h1>Waifu Prompter</h1>
  <p>An offline-first, JSON-driven prompt editor for anime characters and scenes.</p>
  <p><a href="https://waifu-prompter.onrender.com">Web app</a> · <a href="https://github.com/novasploit666/waifu-prompter/releases">Downloads</a> · <a href="docs/USAGE.md">User guide</a></p>
</div>

## Overview

Waifu Prompter turns configurable attributes into editable image-generation prompts. It runs locally, requires no account or API key, and works alongside your preferred image generator. It generates text, not images.

## Features

- Searchable attributes, collapsible categories, positive and negative prompts.
- Randomization, field locks, outfit conflict handling, presets and prompt history.
- Editable JSON datasets with import, export, backups and recovery.
- Six bundled templates, with a searchable community catalog hosted on GitHub.
- Light and dark themes, compact mode, responsive layouts and built-in help.

## Downloads

Get published packages from [GitHub Releases](https://github.com/novasploit666/waifu-prompter/releases). The source version is 1.1.0; new packages are published after platform acceptance testing.

| Platform | Package | Target |
| --- | --- | --- |
| Linux | AppImage, RPM | x86_64 |
| Windows | EXE, MSI | Windows 10/11 x86_64 |
| Android | APK | ARM64, API 26+ target |
| Web | [Open application](https://waifu-prompter.onrender.com) | Modern desktop and mobile browsers |

Windows, Android and RPM are new distribution targets; see the [QA checklist](docs/QA.md) for outstanding verification. Linux does not require a particular desktop environment. Native transparency and WebKitGTK compatibility depend on the system.

### Linux

Download the AppImage, then run the following in its directory (adjust the filename to match the download):

```sh
chmod +x Waifu-Prompter-1.1.0-linux-x86_64.AppImage
./Waifu-Prompter-1.1.0-linux-x86_64.AppImage
```

If FUSE is unavailable, try `--appimage-extract-and-run`. For an RPM package on Fedora or a compatible distribution:

```sh
sudo dnf install ./Waifu-Prompter-1.1.0-linux-x86_64.rpm
```

### Windows and Android

Run the EXE or MSI installer on Windows. The installer configuration includes an offline WebView2 installer. Windows packages are not Authenticode-signed and may trigger SmartScreen warnings.

On Android, open the signed APK and allow installation from the selected source if prompted. Keep the same signing identity for upgrades. Export important data before uninstalling.

For integrity verification, compare the downloaded file's SHA-256 digest with the corresponding entry in the release's `SHA256SUMS` file.

## Usage

Select a dataset, choose attributes, generate a prompt and copy it into your image generator. Use **Data** to manage datasets, **Characters** for presets and history, **Templates** for ready-made datasets, and **?** for help.

Official templates are bundled for offline use. Refresh the catalog to discover community contributions; imported templates remain local and can be edited independently. See [template contributions](templates/README.md) and [AI dataset prompts](PROMPT.md).

Native datasets and backups live in the application's configuration directory. On the web, datasets and backups use IndexedDB. Presets and history use IndexedDB; selections and preferences use localStorage. There is no automatic cross-device synchronization. Export important data before clearing browser storage or uninstalling an application.

## Development

The project uses Tauri 2, Rust, vanilla HTML/CSS/JavaScript and Node.js 22. Install the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your platform and stable Rust (1.89 or newer).

```sh
git clone https://github.com/novasploit666/waifu-prompter.git
cd waifu-prompter
npm ci
npm run sync:data
npm test
cargo check --locked --manifest-path src-tauri/Cargo.toml
npm run dev
```

On Fedora, install the native build dependencies:

```sh
sudo dnf install gcc gcc-c++ make pkgconf-pkg-config webkit2gtk4.1-devel openssl-devel curl wget file libappindicator-gtk3-devel librsvg2-devel nodejs npm git rpm-build
```

Build Linux packages with `npm run build -- --bundles appimage,rpm`. For Windows and Android setup, see [cross-platform development](docs/CROSS-PLATFORM.md).

To run the web frontend locally:

```sh
npm run sync:data
python3 -m http.server 8080 --directory ui
```

Open [localhost:8080](http://localhost:8080). The deployed HTTPS site supports PWA installation and offline use after successful caching.

### Project structure

```text
.github/workflows/  CI, platform builds and release automation
docs/               User and developer documentation
scripts/            Asset synchronization and validation
src-tauri/          Shared native backend and platform integration
templates/          Canonical official and community datasets
tests/              Automated regression tests
ui/                 Shared frontend and generated assets
data.json           Canonical starter dataset
PROMPT.md           AI dataset creation and editing prompts
```

Edit canonical sources rather than generated frontend copies. Run `npm run sync:data` and `npm run validate:templates` before committing.

## Documentation and contributions

[Architecture](docs/ARCHITECTURE.md) · [Contributing](CONTRIBUTING.md) · [Release procedure](docs/RELEASING.md) · [Changelog](CHANGELOG.md)

Report bugs through [GitHub Issues](https://github.com/novasploit666/waifu-prompter/issues/new/choose). Include your OS, application version, reproduction steps and relevant logs. Remove private datasets and credentials before attaching files.

## License

Created and maintained by [novasploit666](https://github.com/novasploit666). Released under the [MIT License](LICENSE).
