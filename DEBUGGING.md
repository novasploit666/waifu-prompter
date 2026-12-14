# Troubleshooting

Run `npm ci`, `npm run sync:data`, `npm run validate:templates`, `npm test` and `cargo check --locked --manifest-path src-tauri/Cargo.toml` from the repository root. For native startup logs use `npm run dev`. For web issues use browser developer tools and inspect the console and network requests.

For template failures, verify connectivity, catalog paths and checksums. For stale web assets, close existing application tabs and reopen after the service worker updates. Export data before clearing site storage.

For dataset recovery, use Data Manager's backup restore or export a copy before editing. Do not delete the native lock file while an application instance is running.

For build failures, inspect the first failing step in GitHub Actions. Platform setup is documented in [docs/CROSS-PLATFORM.md](docs/CROSS-PLATFORM.md). Record runtime results using [docs/QA.md](docs/QA.md).
