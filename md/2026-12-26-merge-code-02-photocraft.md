# 2026-12-26 Merge Record 02 — `photocraft` (`v1.7.6`)

- Pre-merge fork HEAD: `ed34487af9` (`v1.7.5`)
- Upstream tip merged: `3f0f2be1e4` (`3,680` commits, `2,441` non-merge over `8514f6e448..3f0f2be1e4`)
- Merge commit: `af2e68bfda16` (`1873 files changed, 144334 insertions(+), 11037 deletions(-)`)
- Verified code HEAD: `f66bbdc85a09b487cef707b5148a171c250442b7`
- `craft-i18n.rev`: `3cce58e1cf01573ef18ab2d80680fa1678045cbb`
- Menu parity: `714 of 718 menu items live (99.4%)`

## Conflicts resolved (23)

1. `ATTRIBUTION.md`: kept both fork `logo.png` and `crates/ui-egui/i18n/fork/<locale>/` rows alongside upstream updates.
2. `Cargo.lock`: synced `121` `craft-libs` entries to `d9ca93445ff6844c719db43a7ac32793132c30aa`.
3. `Cargo.toml`: aligned all `48` root `craft-libs` pins to `d9ca93445ff6844c719db43a7ac32793132c30aa`.
4. `crates/engine-core/Cargo.toml`: aligned `craft-pcraft-tip` to `d9ca93445ff6844c719db43a7ac32793132c30aa`.
5. `crates/ipp/Cargo.toml`: aligned `craft-ipp` to `d9ca93445ff6844c719db43a7ac32793132c30aa`.
6. `crates/engine-core/src/cmd/layer_copy_cmds.rs`: kept fork `cut` / `cut_source` / `prior_src` rollback alongside upstream `by_place` / `activate` / `used`.
7. `crates/engine-core/src/new_layer.rs`: kept `aboveClipGroup` alongside upstream `open_top_group`.
8. `crates/engine-paint/src/cmd/paint_cmds.rs`: kept `bucket_fill_inks_with_gap_closing` (`closeGaps`) alongside upstream `paint_gradient_inks`.
9. `crates/ui-base/build.rs`: ported fork `i18n/fork/ja/{photocraft,common}.tsv` overlay embedding into `ui-base`.
10. `crates/ui-base/src/i18n.rs`: retained `JAPANESE_FONT_SAMPLE` and fork Japanese font sample handling.
11. `crates/ui-egui/build.rs`: adopted upstream file (`0` diff vs `af2e68bfda^2`).
12. `crates/ui-egui/src/canvas/tools/move_tool.rs`: kept `locked_hit_at` / `may_transfer` and refused transfers from non-layered modes.
13. `crates/ui-egui/src/menus/workspace_ui.rs`: kept `workspace_full_reset` alongside upstream workspace updates.
14. `crates/ui-egui/src/panels/layer_transfer.rs`: adapted to upstream signatures and non-`Copy` `LayerBox`.
15. `crates/ui-egui/src/panels/layer_transfer/tests.rs`: kept upstream and fork tests with non-`Copy` `LayerBox`.
16. `crates/ui-egui/src/panels/layers_tree.rs`: adopted upstream file (`0` diff vs `af2e68bfda^2`).
17. `crates/ui-egui/src/panels/panel_docking.rs`: adopted upstream file (`0` diff vs `af2e68bfda^2`).
18. `crates/ui-egui/src/prefs/prefs_ui/dialogs.rs`: adopted upstream file (`0` diff vs `af2e68bfda^2`).
19. `crates/ui-egui/src/shape_stroke_width_alert_title_tests.rs`: kept fork-adapted assertions aligned with `LINE_WEIGHT_RANGE`.
20. `crates/ui-egui/src/tool_shift_cycle_order_tests.rs`: retained plain-`W` `Sam3Select` cycle expectation.
21. `crates/ui-egui/src/tools/brush_cursor.rs`: retained `quick_selection_badge` / `bar_badge`.
22. `crates/ui-egui/src/tools/move_box.rs`: retained `grabbed_layer` and adapted 3-arg `drag_to` / `release`.
23. `crates/ui-egui/tests/it/system_locale.rs`: combined upstream `with_system_tags` hook with fork `ja-JP` `ui.menu.list` assertion.

## Post-merge repairs (8 commits)

- `47698f5fa1`: wrapped `land_copies` closure for `rustfmt`.
- `e40d26eb24`: adapted `layer_transfer.rs` and `move_box.rs` to updated upstream signatures.
- `2859a59f48`: restored `Queryable` import in `system_locale.rs`.
- `7a2071e733`: extracted `take_raise_request` from `extra_windows` (`document_windows.rs`).
- `7a2a72dd40`: extracted `handle_floating_close` and dropped unit `let`-binding (`document_windows.rs`).
- `1f77b3126c`: refused cross-document layer transfer from non-layered modes such as Duotone.
- `dd350002b8`: restored fork expectations for plain-`W` `Sam3Select` cycle and `ja-JP` `system_locale`.
- `f66bbdc85a`: combined upstream `with_system_tags` hook with `ja-JP` `ui.menu.list` check in `system_locale.rs`.
