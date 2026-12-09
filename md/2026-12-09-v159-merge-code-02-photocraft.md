# `photocraft` Upstream Sync (`6e4738d463..892970771c`, Release `v1.5.9`)

## Merge Summary

- Merge commit: `512975e9a1146e5b7922c9548d9f893ce2c5e7b7` (parents `6e4738d463cba42728f1fcab7cd30767b9c003be` fork, `892970771c8b07b26d0aac62b40eadcff07bed2e` `upstream/main`)
- Upstream volume: `916` commits (`517` non-merge); parent diff `391 files changed, 25,236 insertions(+), 2,399 deletions(-)`
- Conflict files (`22`): `Cargo.lock`, `Cargo.toml`, `apps/photocraft/tests/windows_delay_loads.rs`, `crates/engine-core/Cargo.toml`, `crates/engine-core/src/prefs/saved.rs`, `crates/ipp/Cargo.toml`, `crates/ui-egui/src/canvas/cursor_policy.rs`, `crates/ui-egui/src/canvas/paint_tool.rs`, `crates/ui-egui/src/canvas/tool_feedback.rs`, `crates/ui-egui/src/canvas/tools/retouch.rs`, `crates/ui-egui/src/canvas/tools/selection.rs`, `crates/ui-egui/src/panels/options_bar.rs`, `crates/ui-egui/src/panels/options_bar/selection.rs`, `crates/ui-egui/src/prefs/prefs_ui/tests.rs`, `crates/ui-egui/src/state/tool_options.rs`, `crates/ui-egui/src/tools.rs`, `crates/ui-egui/src/tools/quick_selection_mode_bar_tests.rs`, `crates/ui-egui/src/tools/retouch_ui.rs`, `crates/ui-egui/src/tools/retouch_ui/bar/select.rs`, `crates/ui-egui/src/tools/retouch_ui/tests.rs`, `crates/ui-egui/src/tools/tool_reset.rs`, `crates/ui-egui/src/updates_ui.rs`
- Dual-modified kept files (`38`): see [03-upstream-inventory](2026-12-09-v159-merge-code-03-upstream-inventory.md).

## Post-Merge Repair Commits (`512975e9a1..1e336bf9d5`)

1. **`79a38feffa` — `fix: adapt SAM3, LaMa, and legacy prefs to upstream selection_mode and #12925`**:
   - `crates/ui-egui/src/tools/retouch_ui.rs`: restored `Tool::LamaCleaner` dispatch + `sam3_select_params`/`finish_sam3_selection` alongside upstream `#12925` Quick Selection mode handling.
   - `crates/ui-egui/src/canvas/tools/retouch.rs`: restored the 3 `Tool::Sam3Select` match arms alongside upstream `Tool::QuickSelection`.
   - `crates/ui-egui/src/tools/retouch_ui/bar/sam3_select.rs`: updated `app.ui.selection_mode` field access to `app.ui.selection_mode()`.
   - `crates/ui-egui/src/state/tool_options.rs`: added `Tool::Sam3Select` into `ToolOptions::has_selection_mode` and retained 4 `sam3_*` fields alongside `QuickSelectionMode`.
   - `crates/engine-core/src/prefs/saved.rs`: adopted `LegacyFile::parse` signature taking `&[craft::settings::migrate::LegacyInput<'_>]` while preserving `remap_legacy_window_ids` and `parse_legacy_slots`.
2. **`767101e3ef` — `ui-egui: use web_time::Instant in prefs_ui::save and frame tick for wasm32`**:
   - Switched `std::time::Instant` -> `web_time::Instant` in `crates/ui-egui/src/prefs/prefs_ui/save.rs:3` and `crates/ui-egui/src/app/frame.rs:98` so `cargo xtask wasm` passes alongside `craft-libs`'s `web_time::Instant` autosave clock.
3. **`5eea8c9192` — `ui-egui: align Quick Selection cursor badge test with #12925 empty-selection semantics`**:
   - Updated `tools::retouch_ui::tests::the_quick_selection_cursor_shows_its_mode_badge` (`crates/ui-egui/src/tools/retouch_ui/tests.rs:907-929`) to verify empty-selection `#12925` rules (`Subtract` without a selection acts as `New`, `Alt` without a selection stays `New`) alongside selection-present `+`/`−` swap assertions.
4. **`1e336bf9d5` — `fix: adapt Define Custom Shape row pairing and 6 UI tests to upstream craft-libs changes`**:
   - `crates/ui-egui/src/dialogs/filter_dialog.rs` & `crates/ui-egui/src/canvas/canvas_tool_menu/pen_dialogs.rs`: removed `.full_width().beside_next()` from `__shapePreview` (`custom_shape_preview_row`) and marked the following `"name"` row `.beside()` (`Row::new().fill()` inside `show_across` forced `Name` onto line 2 under `craft-libs` `v1.2.5`).
   - `crates/ui-egui/src/tools/move_mods/tests.rs`: updated `a_nudge_is_one_screen_pixel` for `ZoomScheme::PHOTOSHOP`'s `0.001` floor (`lowest -> 1000`, `craft-libs` `793598f7b4`) while retaining `(1.0 / 6_000.0, 6000)`.
   - `crates/ui-egui/src/canvas/tools/momentary_zoom_scrubby_tests.rs` & `crates/ui-egui/src/control_ui_pointer_zoom_tests.rs`: added the initial `12.0` pt start move before target scrub moves (`craft-libs` `ZoomDrag::START = 12.0`, `#18681`).
   - `crates/ui-egui/src/panels/dock_shift_tab_left_column_tests.rs`: updated `Tab` vs `Shift+Tab` canvas edge assertion for `craft-libs` `EDGE_REVEAL_STRIP = 10.0` (`6e6d98fe72`).
   - `crates/ui-egui/src/polygon_lasso_close_cursor_tests.rs`: updated `ctrl_without_an_outline_keeps_the_cursor` for `craft-libs` `cmd_move_cursor` (`0f4292e894`, `#19882`).
   - `crates/ui-egui/src/info_tool_hint_tests.rs`: floated `info` (`window.panel.float`) so bottom tool-hint lines stay unclipped inside the viewport.

## Retired Fork Workarounds (`#11837`)

- Retired the fork's superseded `#11837` `QuickSelection` mode implementation (`quick_selection_mode_bar_tests.rs` removed via `git rm`, `panels/options_bar/selection.rs::quick_selection_segments` removed, `bar_mode` removed from `tool_feedback.rs`, `ToolOptions::quick_selection_mode: u8` replaced by `QuickSelectionMode`, and `PaintState::drag: InsideSelectionDrag` / `PaintTool::drags_outline` wiring removed from `paint_tool.rs` — noting `inside_selection_op` had already been replaced during `#15449` and `InsideSelectionDrag` remains in `canvas/tools/selection.rs` for other selection tools) in favor of upstream `#12925` (`QuickSelectionMode` in `state/tool_options.rs`, `tools/retouch_ui/bar/select.rs::quick_mode`, `tools/retouch_ui.rs::finish_stroke_with`, and `tools/quick_selection_mode_tests.rs`), while `cursor_policy.rs:75-85` and `tools/brush_cursor.rs:340-382` preserve the minimal `+`/`−` bar-linked `BrushCursor::badge` delta. Remaining fork markers in `md/README.md`: `7`.

## Verification (`1e336bf9d5`) & Cleanup

- All 6 `photocraft_all` stages exited `0` (`photocraft_gates` `617.52s`, `photocraft_targeted_tests` `482.14s`, `photocraft_workspace_tests` `2,307.72s`, `photocraft_panic_hunt` `85.55s`, `photocraft_test_corpus` `1,488.33s`, `photocraft_build_release` `1,943.64s`).
- `photocraft_cleanup` (`product_guard.ps1`): `4/4` product files equal to backup, `0` leftovers, `D:` free `141.46 GB -> 314.87 GB` (`+173.41 GB`).
