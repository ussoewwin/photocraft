# `photocraft` Upstream Sync (`5f38b7ea0d..921d1e6072`, Release `v1.5.8`)

## Merge Summary

- Merge commit: `19757ed53d6c` (parents `5f38b7ea0d` fork, `921d1e6072` `upstream/main`)
- Upstream volume: `408` commits (`204` non-merge); parent diff `456 files changed, 11,436 insertions(+), 151,257 deletions(-)` (merge diff `230 files changed, 11,126 insertions(+), 1,669 deletions(-)`)
- `upstream/main` behind count at verified `HEAD` (`7a7d530e08`): `0`
- Conflict files (`17`): `Cargo.lock`, `Cargo.toml`, `README.md`, `crates/engine-core/Cargo.toml`, `crates/engine-core/src/prefs.rs`, `crates/ipp/Cargo.toml`, `crates/ui-egui/src/canvas/cursor_policy.rs`, `crates/ui-egui/src/canvas/paint_tool.rs`, `crates/ui-egui/src/canvas/tool_feedback.rs`, `crates/ui-egui/src/panels/tool_presets_row_icon_tests.rs`, `crates/ui-egui/src/panels/toolbar.rs`, `crates/ui-egui/src/panels/toolbar_quick_mask_icon_tests.rs`, `crates/ui-egui/src/state.rs`, `crates/ui-egui/src/state/tool.rs`, `crates/ui-egui/src/tools/artboard_smart_guides_tests.rs`, `crates/ui-egui/src/tools/artboard_tool.rs`, `crates/ui-egui/src/tools/retouch_ui.rs`
- Dual-modified kept files (`42`): all 17 conflict files plus 25 auto-merged files across manifests, `engine-core`, `engine`, `io`, `ui-egui`, `automation`, and docs.

## Post-Merge Repair Commits (`19757ed53d..7a7d530e08`)

1. **`ee708d6702` — `fix(ui-egui): borrow RefCell<PaintState> in PaintTool::key`**:
   - Borrowed `self.state.borrow_mut()` inside `PaintTool::key` (`crates/ui-egui/src/canvas/paint_tool.rs`) so Escape-cancelling `Tool::SelectionBrush` reads `state.drag.cancel(...)` cleanly alongside the fork's `RefCell<PaintState>` wrapper.
2. **`733bbf2eff` — `test(ui-egui): scroll Toolbar list to Crop in inline shortcut tests`**:
   - Adding upstream `Tool::SelectionBrush` (with fork `Sam3Select` already in Group 4) moved `Tool::Crop` from row `18` to row `19`, one row below the unscrolled 440 pt `Customize Toolbar` list viewport (`customize_toolbar_inline_shortcut_tests.rs`). Updated `letter_rect(&mut H, Tool)` to scroll via `Event::MouseWheel` when needed without mutating production scrolling.
3. **`7a7d530e08` — `fix(ui-egui,tests): align crop filter bar, SelectionBrush crosshair, and winprint PDF test`**:
   - `crates/ui-egui/src/panels/layers.rs`: retired the fork's `#17660` outer `LayerFilterBar` + `.filter_bar(false)` workaround now that upstream `#21144` (`LayersPanel::filter_enabled(false)`) keeps the filter bar inside `LayersPanel` during both normal and `crop_rows` states, restoring `crop_layers_panel_commit_tests` while keeping `layer_filter_ui::deselect_hidden`.
   - `crates/ui-egui/src/tools/brush_cursor.rs`: passed `badge` to `BrushCursor::badge` for `Tool::QuickSelection` (keeping `#11837`/`#16822` Standard/Precise badged cursors) and applied `ring.marked(centre, Some(badge))` only for `Tool::SelectionBrush` so Caps Lock keeps a plain `PreciseCrosshair`.
   - `apps/photocraft/tests/windows_delay_loads.rs`: checked `!imports.contains(...)` for `windows.data.pdf.dll` and `prntvpt.dll` and `delayed.contains("prntvpt.dll")`, reflecting `craft-libs` `32fb22de8c` runtime PDF DLL loading.

## Retired Fork Workarounds (Converged with Upstream)

- `crates/ui-egui/src/panels/layers.rs`: removed the temporary `#17660` outer `LayerFilterBar` + `.filter_bar(false)` block in `layers()`, using `LayersPanel::filter(Bind::bound(&mut filter))` directly alongside upstream `#21144` `crop_rows` (retaining `deselect_hidden`).
- `crates/ui-egui/src/tools/artboard_tool.rs` & `artboard_smart_guides_tests.rs`: retired `collect_board_content` in favor of upstream `content_rects(&st.doc, id)`.
- `crates/ui-egui/src/panels/{tool_presets_row_icon_tests.rs, toolbar_quick_mask_icon_tests.rs}`: retired fork-local UV helpers in favor of upstream `Glyph` (`(TextureId, [u32; 4])`) and `glyph_of`.
- `crates/ui-egui/src/tools/move_tool.rs`: `clear_move_blocked()` remains intentionally preserved alongside upstream `#19855` locked-layer drag handling (`state.doc.locks_at`).

## Verification (`7a7d530e08`) & Cleanup

- All 6 `photocraft_all` stages exited `0` cleanly (`photocraft_gates` `913.69s`, `photocraft_targeted_tests` `860.26s`, `photocraft_workspace_tests` `1,913.63s` / `20,553 passed`, `photocraft_panic_hunt` `75.92s`, `photocraft_test_corpus` `1,572.22s`, `photocraft_build_release` `2,116.67s`).
- `photocraft_cleanup` (`product_guard.ps1`): `4/4` product files matched backup, `0` leftovers, `D:` free `250.29 GB -> 331.01 GB` (`+80.72 GB`).
