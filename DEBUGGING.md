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
