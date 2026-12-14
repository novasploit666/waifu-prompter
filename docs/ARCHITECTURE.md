# Architecture

The shared frontend lives in `ui/`. `engine.mjs` validates datasets and assembles prompts; `app.mjs` coordinates the UI. `datasets.mjs` selects the native Tauri adapter or browser adapter. `templates.mjs` uses `template-provider.mjs` to load bundled and remote catalogs, verify checksums and import independent local copies.

The desktop entry point (`main.rs`) delegates to `lib.rs`, which owns native dataset commands and application initialization. `platform.rs` isolates desktop window setup. Android uses the same library with a Kotlin document and clipboard bridge. Windows uses native dialogs and WebView2; Linux uses WebKitGTK.

Native datasets use Tauri's application configuration directory. Unix uses flock and Windows uses the standard library file lock alongside an in-process mutex. Browser datasets use IndexedDB. Native and browser presets/history also use IndexedDB; selections, locks and preferences use localStorage. External Android document exports are not guaranteed atomic. There is no automatic device synchronization.

Root `data.json`, `templates/`, `PROMPT.md` and `docs/USAGE.md` are canonical sources. `npm run sync:data` generates frontend copies. The service worker caches web assets. Platform compatibility and storage preservation must be verified using [QA.md](QA.md).
