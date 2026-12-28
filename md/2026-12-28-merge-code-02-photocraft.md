# 2026-12-28 Merge Record 02 — `photocraft` (`v1.7.7`)

- Upstream tip merged: `a1423ee5cd` (`4731` commits, `3020` non-merge over `3f0f2be1e4..a1423ee5cd`)
- Merge commit: `4794b5d6adf4` (`2433 files changed, 151603 insertions(+), 46694 deletions(-)`)
- Verified HEAD: `0fd398f87f34dc2a13f0a5fa3fff5f518422cdf9`
- `craft-i18n.rev`: `3cce58e1cf01573ef18ab2d80680fa1678045cbb`
- Menu parity: `722 of 734 menu items live (98.4%)`

## Conflicts resolved (18)

1. `Cargo.lock`
2. `Cargo.toml`
3. `crates/algo/src/paint.rs`
4. `crates/algo/src/selection.rs`
5. `crates/engine-core/Cargo.toml`
6. `crates/engine-core/src/cmd/layer_copy_cmds.rs`
7. `crates/engine-core/src/cmd/selection_cmds.rs`
8. `crates/engine-core/src/cmd/table/core/select_menu.rs`
9. `crates/engine-paint/src/cmd/paint_cmds.rs`
10. `crates/ipp/Cargo.toml`
11. `crates/ui-egui/src/canvas/canvas_tool_menu.rs`
12. `crates/ui-egui/src/canvas/quick_selection_cursor_tests.rs`
13. `crates/ui-egui/src/canvas/tools/move_tool.rs`
14. `crates/ui-egui/src/menus/workspace_ui.rs`
15. `crates/ui-egui/src/panels/layer_transfer.rs`
16. `crates/ui-egui/src/panels/layer_transfer/tests.rs`
17. `crates/ui-egui/src/tools/brush_cursor.rs`
18. `crates/ui-egui/src/tools/move_box.rs`

## Post-merge commits (7)

- `ebfb0f8df9 chore: sync craft-libs pins to 12413c88fc`
- `bb1d58ea1e style: rustfmt selection.rs, paint_cmds.rs, and brush_cursor.rs after merge`
- `9a25d5dc34 fix(ui-egui): pass whole and zoom args to layer_transfer::begin and move_box::begin`
- `b76571aeed fix(ui-egui): deselect setup fill rect in fork layer_transfer tests for upstream #27053`
- `c8a9e7041a fix(vector): align curvature_knots with craft-libs kappa-curve (#12698)`
- `55f6d8840e Follow craft-libs rounding, magnetic lasso snapping, and sampler pixel centre (#34459)`
- `0fd398f87f Adapt 8 upstream test suites to newer craft-libs (#34459, craft-libs#10991)`
