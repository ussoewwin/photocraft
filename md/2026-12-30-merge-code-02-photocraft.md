# 2026-12-30 Merge Record 02 — `photocraft` (`v1.7.8`)

- Upstream tip merged: `e3a4bb5436` (`2047` commits, `1317` non-merge over `a1423ee5cd..e3a4bb5436`)
- Merge commit: `c48fd70863bb` (`1127 files changed, 81480 insertions(+), 6479 deletions(-)`)
- Verified HEAD: `506ed515e5b134f0c71e96e7805762be439fd140`
- `craft-i18n.rev`: `3cce58e1cf01573ef18ab2d80680fa1678045cbb`
- Menu parity: `725 of 737 menu items live (98.4%)`

## Conflicts resolved (11)

1. `Cargo.lock`
2. `Cargo.toml`
3. `crates/engine-core/Cargo.toml`
4. `crates/engine-core/src/cmd/float_cmds.rs`
5. `crates/ipp/Cargo.toml`
6. `crates/ui-egui/src/app.rs`
7. `crates/ui-egui/src/app/commands.rs`
8. `crates/ui-egui/src/canvas/tools/selection.rs`
9. `crates/ui-egui/src/dialogs/filter_dialog.rs`
10. `crates/ui-egui/src/lib.rs`
11. `crates/vector/src/edit.rs`

## Post-merge commits (8)

- `970c89ae43 chore(deps): sync craft-libs pins to d07d6f8530 and bump zbus to 5.19.1`
- `f4b3b2fd0e fix(ui-egui): drop unused mut in commands.rs and extract reply_control_job helper in jobs_ui.rs`
- `761cb3880d fix(ui-egui,engine-paint): resolve 7 workspace test failures after upstream merge and craft-libs pin bump`
- `c84389eee2 docs(parity): refresh parity-checklist.md from cargo xtask parity`
- `21a25b0517 style(ui-egui): format retouch_ui test and values.rs per rustfmt`
- `560b1cd03f fix(ui-egui): send both axes on unkeepable clone source edit and reuse canceled target on Set`
- `6eaeb8d6cc style(ui-egui): format values.rs begun fallback chain per rustfmt`
- `506ed515e5 fix(ui-egui): clamp unkeepable clone source shown size so LinkedFields matches stored scale`
