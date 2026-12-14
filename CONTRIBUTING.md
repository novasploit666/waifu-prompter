# Contributing

Open an issue before substantial changes. Use a focused branch and pull request; explain the problem, solution and tests. Follow README prerequisites, run `npm ci`, `npm run sync:data`, `npm test` and `cargo check --locked --manifest-path src-tauri/Cargo.toml`.

Edit canonical root data.json, not generated ui/data.json. Test desktop and browser paths when changing shared code. Follow DEBUGGING.md for manual checks. Never commit personal datasets, prompts, secrets or build outputs. Keep lockfiles in sync. Contributions are under the MIT license; preserve existing copyright notices.
