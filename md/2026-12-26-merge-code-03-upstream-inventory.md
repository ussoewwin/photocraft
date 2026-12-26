# 2026-12-26 Merge Record 03 — Upstream Inventory & Fork Markers

## Fork marker verification (`27/27 OK`, `readme_sync=True`)

- `japanese_kana_sample` path updated in `photocraft_sync` MCP `v2.20.0` to follow upstream's move from `crates/ui-egui/src/i18n*` to `crates/ui-base/src/i18n*`.
- All 27 fork markers pass on `photocraft` `f66bbdc85a` and `craft-libs` `d9ca93445f` (`dropped_upstream = 0`, `lost_fork = 0`).

## Dual-modified kept files

- `craft-libs`: **34** kept files differing from both parents (`416eaa1bcd`).
- `photocraft`: **84** kept files differing from both parents (`af2e68bfda`).

Key fork features preserved across both repositories:

- `workspace_full_reset` (`crates/ui-egui/src/menus/workspace_ui.rs`)
- `LamaCleaner` and `Sam3Select` (`crates/engine-core/src/shell_commands.rs`, `tool_shift_cycle_order_tests.rs`)
- `closeGaps` in `paint.bucket` and `select.magicWand` (`crates/engine-paint/src/cmd/paint_cmds.rs`, `crates/algo/src/selection.rs`)
- `cut` / `cut_source` / `prior_src` rollback in `layer.copyToDocument` (`crates/engine-core/src/cmd/layer_copy_cmds.rs`)
- `aboveClipGroup` (`crates/engine-core/src/new_layer.rs`)
- `selection_result_summary` (`selectionArea` / `deltaArea`)
- `japanese_kana_sample` and `i18n/fork/ja/*.tsv` (`crates/ui-base/build.rs`, `crates/ui-base/src/i18n.rs`, `craft-libs/crates/font-manager/src/picker/*`)
- `quick_selection_badge` (`crates/ui-egui/src/tools/brush_cursor.rs`)
- `window_vid` / `note_document` (`crates/ui-egui/src/canvas/document_windows.rs`)
- `brush_picker_content_size` (`crates/ui-egui/src/tools/brush_picker.rs`)
