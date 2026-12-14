# Road to v1.0.0
Baseline: uploaded GitHub snapshot 2c31960d2c5d6463d4c532de670a91e70528f963.

## Phase 1 — Desktop stabilization
- [x] Adjustable opacity and preference persistence (source)
- [x] Top-layer dropdown and keyboard navigation (source)
- [x] Category state correction (source)
- [x] Explicit Wayland pin limitation and manual KDE fallback (source)
- [x] Request native window icon (source)
- [ ] Verify all above on Fedora KDE Wayland and AppImage
- [ ] Native KWin blur integration investigation
- [ ] Window size/position persistence

## Subsequent phases
- [ ] Phase 2: data safety and recovery
- [ ] Phase 3: shared frontend refactoring
- [ ] Phase 4: responsive website and PWA
- [ ] Phase 5: optional character engine enhancements
- [ ] Phase 6: documentation and CI/release automation
- [ ] Phase 7: clean environment tests and stable v1.0.0 AppImage release

## Phase 2 — Data safety (partial implementation)
- [x] Unique temporary writes and sync, in-process mutex (source)
- [x] Explicit default recovery and backup restore UI (source)
- [x] Category validation alignment (source)
- [ ] Cross-process locking and stale-write detection
- [ ] Backup retention controls
- [ ] Native preference persistence across execution modes
- [ ] Full schema migration tests and runtime verification

## Phase 3 — Modular frontend
- [x] Extract stylesheet, ES module controller, engine and storage adapters (source)
- [x] Canonical root dataset with generated web asset
- [ ] Verify Tauri module loading and desktop regression tests
- [ ] Verify browser storage and recovery regression tests
- [ ] Finish moving recovery/import/export and dropdown UI into dedicated modules
- [ ] IndexedDB and responsive PWA (Phase 4)

- [x] Eight Node engine/storage tests passed
- [ ] Browser startup smoke test (headless run timed out)

## Phase 4 update
Responsive browser CSS, IndexedDB adapter, searchable options, manifest, offline shell and Pages workflow implemented. Browser runtime and deployment pending. Phase 1–3 outstanding items retained.

## Phase 5 — Character engine
- [x] Randomization locks and outfit conflict rules (source)
- [x] Versioned character presets with JSON import/export (source)
- [x] Explicit generation history, last 100 entries (source)
- [ ] Desktop/mobile runtime tests, preset round trip, storage quota and lock persistence
- [ ] Native preset export dialog and cross-tab write protection
- [ ] Dataset rename/delete lock preference migration
- [ ] Earlier phase runtime and release blockers remain open

## Phase 6 — Documentation and release engineering
- [x] README, MIT attribution, changelog, contribution and architecture docs
- [x] Issue templates and CI source checks
- [x] Manual AppImage build and draft release workflows (source only)
- [ ] Verify GitHub workflows and exact artifact on clean Linux
- [ ] Complete earlier phase blockers before publishing v1.0.0

## Phase 7 — feature freeze
Responsive CSS corrected to 3/2/1 columns on web, independent of compact mode. Native layout unchanged. Cache version bumped. Node tests 14/14 passed; browser runtime blocked by administrator policy, Rust compiler unavailable. Release and deployment remain on hold until manual regression tests and remaining safety blockers are resolved or explicitly accepted.

### Phase 7.1
Compatibility and data safety patch; PROMPT.md added. Release remains blocked on native and browser runtime verification.

### Phase 7.2 — UX candidate
- Unix advisory cross-process dataset lock, native preset save dialog, transactional preset/history storage implemented in source; fresh runtime verification required.
- KDE compositor blur, automatic Wayland pin and geometry persistence remain deferred; manual Keep Above fallback retained. Backup retention remains manual to avoid deleting user data.
- No release or deployment until user feedback, runtime regression and AppImage checks.
