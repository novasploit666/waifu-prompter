# Architecture

The HTML/CSS interface delegates events to app.mjs. engine.mjs contains shared prompt assembly, validation, randomization and preset matching. datasets.mjs routes storage to the desktop or browser adapter; some recovery and UI orchestration remains in app.mjs.

Desktop: Tauri invokes Rust commands for JSON files, backups and recovery. In-process serialization does not prevent independent process conflicts. Browser: IndexedDB stores datasets/backups/recovery, with legacy localStorage migration. Preferences, presets and history remain in localStorage. No cross-device sync exists.

Root data.json is canonical; sync-data.mjs generates ui/data.json. The service worker caches web assets, not a cloud copy of personal data. Native Wayland stacking and blur are compositor-dependent. See ROADMAP.md for unresolved reliability and runtime issues.
