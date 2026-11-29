# Waifu Prompter

A compact, offline, JSON-driven desktop prompt builder for anime character design. Built with Tauri 2, Rust and vanilla HTML, CSS and JavaScript.

## Features

- 35 configurable dropdowns with separate display labels and prompt values.
- Editable, semicolon-separated prompts and optional negative prompts.
- Copy to clipboard, resizable window and always-on-top control.
- Create, import, edit, reorder and export JSON configurations.
- No API key or online service required for prompt assembly.

## Getting started on Fedora

Install the native development dependencies:

```bash
sudo dnf install gcc gcc-c++ make pkgconf-pkg-config webkit2gtk4.1-devel openssl-devel curl wget file libappindicator-gtk3-devel librsvg2-devel nodejs npm git
```

Install Rust using the instructions at https://rustup.rs/ and load its environment (`source "$HOME/.cargo/env"`). Verify `rustc --version`, `cargo --version`, `node --version` and `npm --version`.

From the repository root:

```bash
npm install
npm run dev
```

To build a Fedora RPM:

```bash
npm run build -- --bundles rpm
```

Build artifacts are normally under `src-tauri/target/release/bundle/`. See the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for other platforms and distro-specific dependencies.

## Usage

Select characteristics, click **Generate prompt**, then **Copy prompt**. Paste the result into your preferred image generator. Enable the negative prompt switch when needed. Use **Pin** to request always-on-top (support depends on the desktop compositor, especially on Wayland). Ctrl+Enter generates a prompt.

Open **Data** to create or import a configuration, edit dropdowns and options, reorder fields, or export JSON. Save to activate the configuration. The full outfit field overrides upper and lower outfit selections.

## Project layout

```text
waifu-prompter/
├── data.json          # Starter configuration
├── package.json       # Tauri CLI scripts
├── ui/index.html      # Entire frontend
└── src-tauri/         # Native Rust application and configuration
```

Each dropdown has an ID, label, template and options. Options have a display label and prompt value. The template substitutes `{value}`; unselected fields are omitted. Array order determines prompt order. Native edits are saved in the OS application configuration directory, not the starter file. Browser preview (`ui/index.html`) uses embedded defaults and localStorage; native pinning is unavailable there.

## Development status

Initial source implementation. Native compilation and desktop behavior have not yet been verified. The CI workflow checks the Rust project on Linux; it does not test GUI behavior. Contributions are welcome; see [CONTRIBUTING.md](CONTRIBUTING.md).

## License

[MIT](LICENSE).
