# Cumulative debugging checklist
No runtime tests have been completed. Mark only after testing on Fedora.

## Core and storage
- [ ] Launch dev, native binary and AppImage; verify same XDG config directory and default data.json creation.
- [ ] Restart; default dataset loads and custom datasets remain.
- [ ] Ignore unrelated package.json and malformed JSON; migrate legacy valid data.
- [ ] Create named dataset; reject duplicate and unsafe names.
- [ ] Switch datasets; save and reload edits; discard/cancel unsaved edits.
- [ ] Native import/export, cancellation, invalid input and duplicate names.
- [ ] Raw editor apply, validation and unsaved changes protection.
- [ ] Add/remove/reorder dropdowns and options; check spacing.
- [ ] Generate/copy positive and negative prompts; semicolon separator; outfit conflicts.
## UI
- [ ] Negative prompt switch and keyboard accessibility.
- [ ] Dark/light colors, native dropdown readability, theme persistence.
- [ ] Pin/unpin and hover descriptions; verify compositor behavior.
- [ ] Glass transparency and readability.
- [ ] Collapse/expand categories without losing selections; custom category.
- [ ] Sticky search; match labels and prompt text; arrows, Use, keyboard and no results.
- [ ] Compact mode, narrow resize, footer accessibility and preference persistence.
## New features
- [ ] Rename custom dataset; reject existing name; cancel safely; preserve selections.
- [ ] Delete custom dataset; cancel safely; return to default; protect data.json.
- [ ] Verify backups before overwrite, rename and delete in config/backups; restore by importing a backup under a new name.
- [ ] Verify failed backup blocks mutation; check unrelated JSON untouched.
- [ ] Restore selections after restart and dataset switch; reorder options without changing selected meaning; removed options clear.
- [ ] Reset all selections; generate base prompt; restart and confirm reset persists.
- [ ] Randomize repeatedly; valid nonempty options only; no full/separate outfit conflict; empty dataset works.
- [ ] Browser preview fallback; storage quota errors; native runtime remains authoritative.

## Phase 1 regression tests (pending)
- [ ] KDE Wayland: pin button explains compositor limitation; use Keep Above Others manually.
- [ ] X11: pin/unpin request succeeds.
- [ ] Opacity 25–100%, both themes, restart persistence.
- [ ] KWin Blur effect enabled; distinguish translucency from actual desktop blur.
- [ ] Dropdowns at viewport edges, inside Data Manager, long lists, keyboard arrows/Home/End/Enter/Escape, outside click.
- [ ] Category state after search, expand all and collapse all.
- [ ] Native title-bar icon and in-app icon on dev and AppImage.
- [ ] Window size and position persistence (not implemented yet).

## Phase 2 regression tests
- [ ] Corrupt default: original retained, explicit reset works
- [ ] Restore backup to new and existing dataset
- [ ] Invalid schema/category rejected by both validators
- [ ] Interrupted save leaves original or complete replacement
- [ ] Simultaneous commands within one process
- [ ] Export via alias into managed directory rejected
- [ ] Browser storage quota failure preserves old data
- [ ] Browser corrupt store recovery
- [ ] Phase 1 regression tests

## Phase 3 — Modular frontend
- [x] Extract stylesheet, ES module controller, engine and storage adapters (source)
- [x] Canonical root dataset with generated web asset
- [ ] Verify Tauri module loading and desktop regression tests
- [ ] Verify browser storage and recovery regression tests
- [ ] Finish moving recovery/import/export and dropdown UI into dedicated modules
- [ ] IndexedDB and responsive PWA (Phase 4)

- [x] Eight Node engine/storage tests passed
- [ ] Browser startup smoke test (headless run timed out)

## Phase 4 — browser regression
- [ ] Android/iOS touch layout and keyboard
- [ ] IndexedDB migration, rename/delete, backup/restore, quota failure and multiple tabs
- [ ] Install PWA, reload offline, update cache
- [ ] GitHub Pages subpath and clipboard/export
- [ ] Desktop regression; pin/glass remain visible

## Phase 5 — Character engine
- [x] Randomization locks and outfit conflict rules (source)
- [x] Versioned character presets with JSON import/export (source)
- [x] Explicit generation history, last 100 entries (source)
- [ ] Desktop/mobile runtime tests, preset round trip, storage quota and lock persistence
- [ ] Native preset export dialog and cross-tab write protection
- [ ] Dataset rename/delete lock preference migration
- [ ] Earlier phase runtime and release blockers remain open

## Phase 6 — Release engineering
- [ ] CI passes on GitHub (including locked Rust check)
- [ ] Pages deploys and PWA works offline
- [ ] Manual AppImage build succeeds; SHA256SUMS verifies
- [ ] Exact artifact runs on Fedora KDE Wayland and clean Linux
- [ ] Draft release uses tested commit and artifact; no automatic publication
- [ ] README download link points to real published asset after release

## Phase 7 — release gate (feature freeze)
- [x] Reconstructed original snapshot plus patches 1–6; 14 Node tests passed.
- [x] CSS enforces web 1/2/3 columns at <600 / 600–1023 / >=1024 CSS pixels in both modes.
- [ ] Verify computed columns at 360, 599, 600, 768, 1023, 1024, 1366px; no horizontal overflow.
- [ ] Browser smoke test: Chromium navigation blocked by environment administrator policy; not verified.
- [ ] Run npm ci, npm test, cargo check --locked --manifest-path src-tauri/Cargo.toml, npm run dev.
- [ ] Test all prior checklist items, especially data recovery using disposable datasets, cross-instance writes, dropdowns, clipboard, presets, history and offline PWA.
- [ ] Verify short landscape viewport, mobile keyboard, touch, light/dark themes and compact mode.
- [ ] Resolve or document KDE pin/blur limitations; verify native icon and window persistence.
- [ ] Build and test exact AppImage on Fedora and clean Linux before publishing; verify SHA256.
- [ ] Deploy website only after approval; test HTTPS, project subpath and service worker update.

## Phase 7.1
- Replaced test-only structuredClone with shared JSON clone; 14/14 pass on Node 22.16.0. Older Node runtime not available for retest.
- Replaced Object.hasOwn for older WebKit compatibility; recovery dialog opens before storage listing; lock preferences migrate on rename/delete.
- Added optimistic stale-save checks in browser and native adapters; native Rust compile and concurrent process tests pending.
- Native restore refuses invalid/unrelated targets; browser invalid recovery data archived.
- Remaining: cross-process locking, KDE blur/pin/geometry, native preset export, cross-tab character preferences, IndexedDB/PWA and native runtime QA, release CI.

## Phase 7.2 — user-experience candidate

Fedora user reported Phase 7.1 test suite success and native Cargo launch. Phase 7.2 changes require a fresh build. Unix managed dataset operations now hold an advisory flock on `.dataset.lock` across the operation, in addition to the process mutex. Never remove the lock file while the app is running. External editors do not honor this lock. Native preset export uses the save dialog. Presets/history migrate lazily into IndexedDB on both platforms; original localStorage values remain as migration backups, not live copies. Locks and preferences remain localStorage.

- [ ] Run `cargo check --locked --manifest-path src-tauri/Cargo.toml` and `npm run dev`.
- [ ] Two independent app processes: edit the same disposable dataset; second stale save must fail; close both and reopen.
- [ ] Export preset via native dialog; cancel; export outside managed config; reimport.
- [ ] Verify existing presets/history migrate, restart, then create/delete concurrently in two browser tabs.
- [ ] Verify history limit and clear; do not clear browser storage with real data.
- [ ] Check browser 390/768/1366 CSS widths in both modes, offline reload, and actual clipboard.
- [ ] Check KDE Keep Above manual fallback and opacity; native compositor blur and geometry persistence remain unimplemented.
- [ ] Backup retention remains manual; do not delete recovery files automatically.

Local validation: Node 22 engine tests and syntax checks. Rust toolchain unavailable here; no claim of native or IndexedDB runtime verification for this patch.

## Phase 7.4 verification

- Check Help opens offline, all six prompts copy correctly, and light/dark layout at 320, 600 and 1024px.
- Verify mobile keyboard does not dismiss option search.
- Test 10 MB import rejection, unsaved browser navigation warning and native backup restore with disposable datasets.
- Native compile, actual compositor icon, browser IndexedDB and PWA runtime remain to verify. Existing backups are intentionally not automatically deleted.
