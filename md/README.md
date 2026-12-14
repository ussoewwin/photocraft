# Photocraft Documentation Index

This directory holds the round documents (one set per upstream sync), the fork's feature
specifications, and the procedures that keep the two repositories in step.

## Current state (2026-12-15, `v1.6.6` + post-release `9a7b90cf10`)

| Item | Value |
|---|---|
| Release | `v1.6.6` (`660637208c` + post-release MCP fork addition `9a7b90cf10`) |
| Verified code | `9a7b90cf10` (`Add command_list opacity/blend keywords, aboveClipGroup layer placement, and closeGaps for Magic Wand and Paint Bucket` on top of `v1.6.6` `660637208c`) |
| Upstream `photocraft` merged | `d5623f1339..69625b6dc5` (`1,737` commits, `1,095` non-merge) at merge `d8b42a086e` (`712` files changed, `+49,047 / -3,439`) |
| `craft-libs` merged | upstream `048ccbe35b..afab6167eb` (`389` commits, `288` files, `+19,663 / -1,467`) at `7f0b3306fb` (`v1.3.1`, changelog on `d31ec1c2b6`) |
| `craft-libs` pins | `Cargo.lock` (`109` entries) + `47+2` manifest refs to `ussoewwin/craft-libs` `7f0b3306fb3cc14b74819aeee89247a341d8b837` |
| `egui` | `dab3e05b3ee4636814834c5d846e12ebcf133dc6` (`= craft::egui_fork::REV`, 14 patches) |
| `winit` | `60d49bec0ab21a0f085dd0f89587771d42fdeda4` |
| Behind upstream at merge | 0 in both repositories (`craft-libs` `afab6167eb`, `photocraft` `69625b6dc5`) |

### Verified suites (all exit 0)

| Stage | Commit | Result |
|---|---|---|
| `photocraft_gates` | `9a7b90cf10` | exit 0, `2,472.74s` |
| `photocraft_targeted_tests` | `9a7b90cf10` | `5,171 passed (6 slow), 12 skipped` + `341 passed, 9,202 skipped`, `1,443.8s` |
| `photocraft_workspace_tests` | `9a7b90cf10` | `24,420 passed (6 slow, 1 flaky retry passed), 99 skipped, 0 failed`, `5,190.89s` |
| `photocraft_panic_hunt` | `9a7b90cf10` | `8 passed, 0 failed, 2 filtered out`, `75.78s` |
| `photocraft_test_corpus` | `9a7b90cf10` | `1 + 38 + 1,451 + 2 + 294 + 802 + 717` (`3,305` passed, `0` failed), `1,605.49s` |
| `photocraft_build_release` | `9a7b90cf10` | 4/4 products match backup + MCP sync (`updated=True, rotated=True, handshake=True`), `2,347.49s` |
| `craftlibs_*` (4 suites) | `7f0b3306fb` | `103 / 6,634 + 162 / exit 0 / 29,833` passed, `3,763.52s` |

Products: `photocraft.exe` 354,414,592 B `548183A50B02380A`; `photocraft.pdb` 24,743,936 B
`50E1092767DA501E`; `photocraft-cli.exe` 150,633,472 B `F7F372B7087ABBD3`;
`photocraft_cli.pdb` 11,874,304 B `F5B2ED543B368A14`; `photocraft-cli 0.24.6 (dev build, 9a7b90cf1)`.

Note on upstream convergence (`v1.5.7`–`v1.5.9` / `craft-libs v1.2.3`–`v1.2.5`): `craft-libs`
retired its temporary `os_reported` filter in `crates/ui-contract/src/runtime/windows.rs`
(`8f00aad601`) and follows upstream `follow_touch` / `injected::held_button`; in `photocraft`,
`crates/io/src/lib.rs` releases `psd_gate::AdmissionGuard` before `text_import::prepare`
(`0c0b0729d1`), `crates/ui-egui/src/panels/layers.rs` (`7a7d530e08`) retires the fork's `#17660`
outer `LayerFilterBar` workaround, `apps/photocraft/tests/windows_delay_loads.rs` aligns with dynamic `windows.data.pdf.dll` resolution in `craft-libs` `winprint`, and in `v1.5.9` (`512975e9a1` / `1e336bf9d5`) `photocraft` retires the fork's `#11837` `QuickSelection` workaround (`quick_selection_mode_bar_tests.rs`, `panels/options_bar/selection.rs::quick_selection_segments`, `tool_feedback::bar_mode`, `PaintTool`/`PaintState` `InsideSelectionDrag` wiring, `ToolOptions::quick_selection_mode: u8`) in favor of upstream `#12925` (`QuickSelectionMode`, `retouch_ui::bar::select::quick_mode`, `retouch_ui::finish_stroke_with`, `quick_selection_mode_tests.rs`), adapts Define Custom Shape row pairing to upstream `craft-libs` `Row::new().fill()` inside `show_across`, and updates 6 UI tests for `ZoomDrag::START = 12.0`, `ZoomScheme::PHOTOSHOP`, `EDGE_REVEAL_STRIP = 10.0`, `cmd_move_cursor`, and floated `Info` panel hints.

In Group 4 (`Toolbar`), fork `Tool::Sam3Select` sits beside upstream `Tool::SelectionBrush` (`73` tools total), while `Tool::QuickSelection` follows upstream `#12925` (`QuickSelectionMode`, empty-selection `New` semantics, and inside-selection click/drag in `retouch_ui.rs`) and keeps only the minimal bar-linked `BrushCursor::badge` / `cursor_policy::quick_selection_badge` extension (`tools/brush_cursor.rs:340-382`, `cursor_policy.rs:75-85`) distinct from `Tool::SelectionBrush`'s `ring.marked`.

Note on upstream convergence (`v1.6.3`, `2971165f9d`): upstream `crates/ui-egui/src/panels/layer_transfer.rs` now aggregates pointer state across `ViewportId::ROOT` and all floating viewports via `pointer_status` / `retire_released_viewports` / `prepared_target`, so `crates/ui-egui/src/canvas/document_windows.rs` (`extra_windows`) retires its per-window `crate::layer_transfer::finish(app, ui.ctx())` call and `panel_transfer` sets `viewport: egui::ViewportId::ROOT` while keeping the `t.viewport != ctx.viewport_id()` guard for Move-tool transfers.

Note on `v1.6.4` fork enhancement (`8eff91c6b9`): opening a listed recent file whose path no longer exists on disk (`std::io::ErrorKind::NotFound`) now calls `PhotocraftApp::prune_missing_recent` (`crates/ui-egui/src/app/files.rs:51`) from both synchronous (`crates/ui-egui/src/file_open.rs:358`) and background (`crates/ui-egui/src/jobs_ui.rs:724`) open-failure paths, removing it from `ui.recent_files`, `prefs.file_handling.recent_files`, and `thumbnail_cache` while leaving existing unreadable files listed. See [Missing recent-file auto-pruning](prune-missing-recent-files.md).

Note on post-`v1.6.6` MCP & automation fork enhancements (`9a7b90cf10`): `command_list` adds opacity / blend-mode search keywords for `layer.setProps` and `layer.layerStyle.blendingOptions` (`crates/engine-core/src/registry.rs`), `layer.new.layer` adds `"position": "aboveClipGroup"` (`crates/engine-core/src/new_layer.rs`, `clip_group::top_of`), and `select.magicWand` / `paint.bucket` add `"closeGaps": 0..=32` morphological line-art gap closing (`crates/algo/src/{selection,paint}.rs`, `selection_cmds.rs`, `paint_cmds.rs`), while `photocraft_sync` runs the MCP/gap-closing test pack in `photocraft_targeted_tests`, automates `photocraft-cli.exe` installation with live `.old.<ts>.<pid>` rotation + sequential stdio JSON-RPC `fork_e2e` verification, and enforces 24 fork markers across preflight, job start, and release publish. See [MCP & automation fork enhancements](mcp-fork-enhancements.md).

### Fork markers still required after a merge (24)

`command_ids_sam3_lama`, `quick_selection_badge`, `quick_selection_brush_badge`,
`localized_fonts_ui`, `move_tool_pick_cmds`, `windows_dir_flush`, `single_instance_refused`,
`prune_missing_recent_fn`, `prune_missing_recent_open`, `prune_missing_recent_jobs`,
`prune_missing_recent_tests`, `mcp_search_keywords_opacity`, `mcp_search_keywords_setprops`,
`clip_group_top_of`, `new_layer_above_clip_group`, `layer_menu_above_clip_group`,
`wand_bucket_close_gaps_algo`, `bucket_close_gaps_algo`, `wand_close_gaps_cmd`,
`bucket_close_gaps_cmd`, `bucket_close_gaps_atn_guard`, `lama_cleaner_engine_paint`,
`lama_cleaner_plugin`, `mcp_fork_spec_doc`. Two earlier markers have been retired: `localized_fonts_text` (2026-12-05, `crates/text/src/fonts.rs` matches upstream) and `quick_selection_mode` (2026-12-09 `v1.5.9`, superseded by upstream `#12925` `QuickSelectionMode`).

The SAM 3 bar lives in `crates/ui-egui/src/tools/retouch_ui/bar/sam3_select.rs`; `bar/select.rs` is
upstream's file plus the two lines the fork adds to it (the bar's Select and Mask), so a future
upstream change there has a 2-line surface to conflict with.

Object Selection needs no marker for the same reason: upstream now carries `ObjectFinderMode`
(`state/tool_options.rs:13`), `object_finder_mode` (line 36), `finder_buttons` and
`object_selection`, and the fork's copies are byte-identical to upstream (`0` lines of diff), so the
fork contributes nothing there and nothing has to be released.

## Round documents

Newest first. Each set is `-00-index`, `-01-craft-libs`, `-02-photocraft`,
`-03-upstream-inventory`, `-04-upstream-code`.

- 2026-12-14: `2026-12-14-merge-code-00-index.md` (`v1.6.6` / `craft-libs` `v1.3.1`)
- 2026-12-13: `2026-12-13-merge-code-00-index.md` (`v1.6.5` / `craft-libs` `v1.3.0`)
- 2026-12-12: `2026-12-12-merge-code-00-index.md` (`v1.6.3` / `craft-libs` `v1.2.9`)
- 2026-12-11: `2026-12-11-merge-code-00-index.md` (`v1.6.2` / `craft-libs` `v1.2.8`)
- 2026-12-09: `2026-12-09-v159-merge-code-00-index.md` (`v1.5.9`)
- 2026-12-07: `2026-12-07-v158-merge-code-00-index.md` (`v1.5.8`) and `2026-12-07-merge-code-00-index.md` (`v1.5.7`)
- 2026-12-05: `2026-12-05-merge-code-00-index.md` (`v1.5.6`)
- 2026-12-03: `2026-12-03-v155-merge-code-00-index.md` (`v1.5.5`) and
  `2026-12-03-merge-code-00-index.md`
- 2026-12-02: `2026-12-02-fix-code-00-index.md`
- 2026-12-01 and earlier: the dated `*-merge-code-*`, `*-fix-code-*` and `*-release-*` files

Older rounds are historical records and are not rewritten.

## Specifications and procedures

- [Upstream merge procedure](upstream-merge-procedure.md): the ordered steps, the gates and the
  evidence each step must leave.
- [Build procedure](build-procedure.md), [build safety](build-safety.md) and
  [deletion criteria](deletion-criteria.md).
- Feature specifications: [SAM 3 selection](sam3-select.md),
  [lama-cleaner CUDA](lama-cleaner-cuda.md),
  [Quick Selection mode buttons](pr-11837-quick-selection-mode-buttons.md) (retired in `v1.5.9`; superseded by upstream `#12925`),
  [Move tool cross-document transfer](pr-11971-move-tool-cross-document-transfer.md),
  [Missing recent-file auto-pruning](prune-missing-recent-files.md),
  [MCP & automation fork enhancements](mcp-fork-enhancements.md),
  [Windows directory flush](pr-12339-windows-directory-flush.md),
  [Japanese font typography](japanese-font-typography-specification.md) and the
  [i18n fork catalogue](i18n-fork-japanese-catalog.md).
- Cross-repository: [craft-libs API breaking changes and fork adaptation](craft-libs-api-breaking-changes-and-fork-adaptation-guide.md),
  [craft-libs parallel management](craft-libs-parallel-management.md).
