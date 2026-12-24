# Photocraft Documentation Index

This directory holds the round documents (one set per upstream sync), the fork's feature
specifications, and the procedures that keep the two repositories in step.

## Current state (2026-12-22, `v1.7.2`; verified `0655a83089`)

| Item | Value |
|---|---|
| Release | `v1.7.2` (`1ff6f9a690`: `CHANGELOG.md` + the five `2026-12-22` round documents); after the verified code commit `0655a83089` (docs-only commit) |
| Verified code | `0655a83089bd7ae6ecaeed16e6d8b1be644d8668` (merge `0134e4b25d` = upstream `8884ac8b5b`; `648` files changed, `+31,259 / -11,022`; post-merge commits `fca7c1d02a`, `74a2e7711f`, `0655a83089`) |
| `craft-libs` merged | upstream `51f9512fe1..fc55f798b2` (`418` commits, `297` non-merge; `367` files, `+27,661 / -1,595`) at `08ccd985da` (0 conflicts, `6` dual-modified kept files; post-merge `2488e26438`, docs `fd50d57643`), `v1.3.7`, pinned at `2488e26438` |
| `craft-libs` pins | `Cargo.lock` (`115` entries) + `47+2` manifest refs to `ussoewwin/craft-libs` `2488e26438c9433940fc52546c9b0c4827d2ec7f` |
| `egui` | `600b52a40c0198f45567e3768eb359182aae7675` (`= craft::egui_fork::REV`; the 14 egui-family `[patch.crates-io]` entries, `egui_fork::PACKAGES`) |
| `winit` | `60d49bec0ab21a0f085dd0f89587771d42fdeda4` |
| `craft-i18n` | `e56d26244b` |
| Behind upstream at merge | 0 in both repositories (`craft-libs` `fc55f798b2`, `photocraft` `8884ac8b5b`) |

### Verified suites (all exit 0)

| Stage | Commit | Result |
|---|---|---|
| `photocraft_gates` | `0655a83089` | exit 0, `2279.66s` (9 steps) |
| `photocraft_targeted_tests` | `0655a83089` | `6,656 (12 skipped)` + `3 (3,445 skipped)` + `595 (12,376 skipped)` passed, `2455.37s` |
| `photocraft_workspace_tests` | `0655a83089` | `30,783 passed (1 slow, 1 flaky), 102 skipped, 0 failed`, `5713.92s` |
| `photocraft_panic_hunt` | `0655a83089` | `8 passed, 0 failed, 2 filtered out`, `350.73s` |
| `photocraft_test_corpus` | `0655a83089` | exit 0, `0` failed; **3,712 passed, 31 ignored**, `2103.81s` |
| `photocraft_build_release` | `0655a83089` | exit 0, `2497.44s`; 4/4 products match backup + MCP sync (`tools=20`, `fork_e2e` 5/5 OK, installed sha256 `73068561934b6fc4`) |
| `craftlibs_*` (4 suites) | `2488e26438` | `114 / 7,936 (3 skipped) + 178 / exit 0 / 33,373 (11 slow, 84 skipped)` passed, `61.08s / 910.77s / 168.59s / 3013.12s` (job `20261222-053023-craftlibs_all-813e19`) |

Products: `photocraft.exe` 407,055,872 B `DAB77619BCBE6206`; `photocraft.pdb` 27,086,848 B
`8C7217541B5EB735`; `photocraft-cli.exe` 165,499,392 B `73068561934B6FC4`;
`photocraft_cli.pdb` 13,185,024 B `97D63D91FAC926C1`; `photocraft-cli 0.24.6 (dev build, 0655a8308)`.

Note on upstream convergence (`v1.5.7`–`v1.5.9` / `craft-libs v1.2.3`–`v1.2.5`): `craft-libs`
retired its temporary `os_reported` filter in `crates/ui-contract/src/runtime/windows.rs`
(`8f00aad601`) and follows upstream `follow_touch` / `injected::held_button`; in `photocraft`,
`crates/io/src/lib.rs` releases `psd_gate::AdmissionGuard` before `text_import::prepare`
(`0c0b0729d1`), `crates/ui-egui/src/panels/layers.rs` (`7a7d530e08`) retires the fork's `#17660`
outer `LayerFilterBar` workaround, `apps/photocraft/tests/windows_delay_loads.rs` aligns with dynamic `windows.data.pdf.dll` resolution in `craft-libs` `winprint`, and in `v1.5.9` (`512975e9a1` / `1e336bf9d5`) `photocraft` retires the fork's `#11837` `QuickSelection` workaround (`quick_selection_mode_bar_tests.rs`, `panels/options_bar/selection.rs::quick_selection_segments`, `tool_feedback::bar_mode`, `PaintTool`/`PaintState` `InsideSelectionDrag` wiring, `ToolOptions::quick_selection_mode: u8`) in favor of upstream `#12925` (`QuickSelectionMode`, `retouch_ui::bar::select::quick_mode`, `retouch_ui::finish_stroke_with`, `quick_selection_mode_tests.rs`), adapts Define Custom Shape row pairing to upstream `craft-libs` `Row::new().fill()` inside `show_across`, and updates 6 UI tests for `ZoomDrag::START = 12.0`, `ZoomScheme::PHOTOSHOP`, `EDGE_REVEAL_STRIP = 10.0`, `cmd_move_cursor`, and floated `Info` panel hints.

In Group 4 (`Toolbar`), fork `Tool::Sam3Select` sits beside upstream `Tool::SelectionBrush` (`74` `Tool` enum variants; `73` in `Tool::ALL`), while `Tool::QuickSelection` follows upstream `#12925` (`QuickSelectionMode`, empty-selection `New` semantics, and inside-selection click/drag in `retouch_ui.rs`) and keeps only the minimal bar-linked `BrushCursor::badge` / `cursor_policy::quick_selection_badge` extension (`tools/brush_cursor.rs:431`, `cursor_policy.rs:81`) distinct from `Tool::SelectionBrush`'s `ring.marked`.

Note on upstream convergence (`v1.6.3`, `2971165f9d`): upstream `crates/ui-egui/src/panels/layer_transfer.rs` now aggregates pointer state across `ViewportId::ROOT` and all floating viewports via `pointer_status` / `retire_released_viewports` / `prepared_target`, so `crates/ui-egui/src/canvas/document_windows.rs` (`extra_windows`) retires its per-window `crate::layer_transfer::finish(app, ui.ctx())` call and `panel_transfer` sets `viewport: egui::ViewportId::ROOT` while keeping the `t.viewport != ctx.viewport_id()` guard for Move-tool transfers.

Note on `v1.6.4` fork enhancement (`8eff91c6b9`): opening a listed recent file whose path no longer exists on disk (`std::io::ErrorKind::NotFound`) now calls `PhotocraftApp::prune_missing_recent` (`crates/ui-egui/src/app/files.rs:51`) from both synchronous (`crates/ui-egui/src/file_open.rs:358`) and background (`crates/ui-egui/src/jobs_ui.rs:786`) open-failure paths, removing it from `ui.recent_files`, `prefs.file_handling.recent_files`, and `thumbnail_cache` while leaving existing unreadable files listed. See [Missing recent-file auto-pruning](prune-missing-recent-files.md).

Note on post-`v1.6.6` MCP & automation fork enhancements (`9a7b90cf10`): `command_list` adds opacity / blend-mode search keywords for `layer.setProps` and `layer.layerStyle.blendingOptions` (`crates/engine-core/src/registry.rs`), `layer.new.layer` adds `"position": "aboveClipGroup"` (`crates/engine-core/src/new_layer.rs`, `clip_group::top_of`), and `select.magicWand` / `paint.bucket` add `"closeGaps": 0..=32` morphological line-art gap closing (`crates/algo/src/{selection,paint}.rs`, `selection_cmds.rs`, `paint_cmds.rs`), while `photocraft_sync` runs the MCP/gap-closing test pack in `photocraft_targeted_tests`, automates `photocraft-cli.exe` installation with live `.old.<ts>.<pid>` rotation + sequential stdio JSON-RPC `fork_e2e` verification, and enforces 26 fork markers across preflight, merge, job start, and release publish. See [MCP & automation fork enhancements](mcp-fork-enhancements.md).

Note on selection result observability (`6cf5bfe25c`, 2026-12-16): the selection commands updated by this commit report the measured selection: `selectionBounds` (content bounds; null when nothing is selected), `selectionArea` (pixels with coverage >= 50 % inside the canvas) and `deltaArea` (area minus the area before the call: 0 for a no-op add, negative for a subtract). `select.magicWand`, `select.colorRange`, `select.similar`, `select.grow`, the `select.modify.*` commands and the polygon selections return them beside `selected`; `select.all`, `select.deselect`, `select.inverse` and `select.rect` return the same three fields without `selected`; other selection commands (`select.reselect`, the channel selections and the smart-selection commands) keep their previous shape. `document.inspect` carries `selectionArea` beside the unchanged `selectionBounds` (`crates/engine-core/src/inspect.rs`, `crates/engine-core/src/cmd/selection_cmds.rs`, `crates/engine-core/src/cmd/table/core/select_menu.rs`; guarding test `selection_commands_report_bounds_area_and_delta`). This is item 1 of the [Control MCP improvement plan](mcp-improvement-plan.md), implemented. See [MCP & automation fork enhancements](mcp-fork-enhancements.md) section 2.4.

Note on the post-`v1.6.9` fork cleanup (`0764c16625`, `fd4eefc602`, 2026-12-18): the fork now follows upstream `#10321` exactly. `TypePrefs.show_font_names_in_english` defaults to `false` again, the `english_font_names` Japanese override is removed (`settings.names_in_english = prefs.type_.show_font_names_in_english`, `crates/ui-egui/src/tools/type_tool/fonts.rs`), and `craft-libs` `crates/font-manager/src/picker/rank.rs` uses upstream `shown_name` again; the fork's `font_names_tests.rs`, `font_picker_tests.rs` override test and `a_japanese_interface_lists_japanese_family_names` are retired and `localized_font_order_tests.rs` is upstream's. Fork marker `localized_fonts_ui` is retired (25 -> 24 markers). The verified suites above were re-run at `fd4eefc602` / `f59cd08e953a` after the cleanup.

### Fork markers still required after a merge (26)

`command_ids_sam3_lama`, `quick_selection_badge`, `quick_selection_brush_badge`,
`move_tool_pick_cmds`, `windows_dir_flush`, `single_instance_refused`,
`prune_missing_recent_fn`, `prune_missing_recent_open`, `prune_missing_recent_jobs`,
`prune_missing_recent_tests`, `mcp_search_keywords_opacity`, `mcp_search_keywords_setprops`,
`clip_group_top_of`, `new_layer_above_clip_group`, `layer_menu_above_clip_group`,
`wand_bucket_close_gaps_algo`, `bucket_close_gaps_algo`, `wand_close_gaps_cmd`,
`bucket_close_gaps_cmd`, `bucket_close_gaps_atn_guard`, `lama_cleaner_engine_paint`,
`lama_cleaner_plugin`, `mcp_fork_spec_doc`, `selection_result_summary`, `japanese_kana_sample`, `brush_picker_content_size`. Three earlier markers have been retired: `localized_fonts_text` (2026-12-05, `crates/text/src/fonts.rs` matches upstream), `quick_selection_mode` (2026-12-09 `v1.5.9`, superseded by upstream `#12925` `QuickSelectionMode`) and `localized_fonts_ui` (2026-12-18: the fork font-name default/override and its November tests were removed to follow upstream `#10321`; font names follow the preference and upstream `shown_name`).

`japanese_kana_sample` (2026-12-19) guards PhotoCraft's Japanese font-picker sample row (`crates/ui-egui/src/i18n.rs:100`: `JAPANESE_FONT_SAMPLE` = `@id	fontPicker.sample	あいうえお`, appended for `ja` when the catalogs lack it) and its trial `a_japanese_interface_samples_the_font_picker_in_kana`; it also checks the craft-libs side (conditions prefixed `craft-libs/` are read from the craft-libs clone): `crates/font-manager/src/picker/rank.rs` `KANA_SAMPLE` / `has_kana_sample` / `sample_choice_auto` / `gets_kana_sample` / `a_kana_sample_needs_every_canonical_vowel`, `crates/font-manager/src/picker/rows.rs` `sample_choice_auto(text.text, shown, text.auto)`, and `crates/font-manager/tests/it/picker.rs` `the_kana_sample_needs_every_canonical_vowel`.

`brush_picker_content_size` (2026-12-20) guards the fork's brush-preset chip popup sizing: the full picker fits its content up to the dropdown's share again (as before upstream #25074), so the Japanese head and preset list are not clipped. In `v1.7.2` (`fca7c1d02a` + `craft-libs` `2488e26438`), `crates/ui-egui/src/tools/brush_picker.rs:519-522` carries the fork note in `field_view`, keeps `CHIP_POPUP_SIZE` and `centered_size(` absent, and calls `.start_size(egui::vec2(384.0, 480.0))` so initial unsaved openings stay `Align::Start` fitting content with vertical resize headroom (`brush_picker_anchor_tests::the_chip_picker_opens_under_the_chip_fitting_its_content`, `brush_picker_fit_tests`) and subsequent openings after user resize centre on the chip (`brush_picker_resize_tests` `#26308`/`#26408`).

`workspace_full_reset` (2026-12-24) is a fork feature matching Photoshop's full UI environment reset: `workspace.reset` (`Window > Workspace > Reset Workspace`) is always enabled in `crates/ui-egui/src/menus/workspace_ui.rs::states` (instead of requiring a prior workspace switch to populate `WorkspaceSet::edited`, while still respecting modal/perspective-crop gates), and `workspace_ui::run(..., WorkspaceCommands::Reset)` resets the full UI environment — docking layout and floating panels, open flyout (`app.ui.flyout`), command palette (`app.ui.palette.open`), `options_bar`, `status_bar`, `context_task_bar`, `task_bar` placement/tracking (`TaskBarPlace::default()` / `TaskBarTrack::default()`), `options_place` (`OptionsBarPlace::default()`), `screen_mode` (`ScreenMode::Standard`), Tab/Shift+Tab hidden chrome (`ChromeToggle::ShowPanels`), and captured workspace extras — and persists both dock and task bar state to preferences while preserving host-owned `menu_bar`.

The SAM 3 bar lives in `crates/ui-egui/src/tools/retouch_ui/bar/sam3_select.rs`; `bar/select.rs` is
upstream's file plus the two lines the fork adds to it (the bar's Select and Mask), so a future
upstream change there has a 2-line surface to conflict with.

Object Selection needs no marker for the same reason: upstream now carries `ObjectFinderMode`
(`state/tool_options.rs:16`), `object_finder_mode` (line 341), `finder_buttons` and
`object_selection`, and the fork's copies of those items are byte-identical to upstream (the file's only fork
delta is the SAM 3 fields), so the
fork contributes nothing there and nothing has to be released.

## Round documents

Newest first. Each set is `-00-index`, `-01-craft-libs`, `-02-photocraft`,
`-03-upstream-inventory`, `-04-upstream-code`.

- 2026-12-22: `2026-12-22-merge-code-00-index.md` (`v1.7.2` / `craft-libs` `v1.3.7`)
- 2026-12-20: `2026-12-20-merge-code-00-index.md` (`v1.7.1` / `craft-libs` `v1.3.6`)
- 2026-12-19: `2026-12-19-merge-code-00-index.md` (`v1.7.0` / `craft-libs` `v1.3.5`)
- 2026-12-18: `2026-12-18-merge-code-00-index.md` (`v1.6.9` / `craft-libs` `v1.3.4`)
- 2026-12-15: `2026-12-15-merge-code-00-index.md` (`v1.6.8` / `craft-libs` `v1.3.3`)
- 2026-12-14: `2026-12-14-merge-code-00-index.md` (`v1.6.6` / `craft-libs` `v1.3.1`)
- 2026-12-13: `2026-12-13-merge-code-00-index.md` (`v1.6.5` / `craft-libs` `v1.3.0`)
- 2026-12-12: `2026-12-12-merge-code-00-index.md` (`v1.6.3` / `craft-libs` `v1.2.9`)
- 2026-12-11: `2026-12-11-merge-code-00-index.md` (`v1.6.2` / `craft-libs` `v1.2.8`)
- 2026-12-09: `2026-12-09-v159-merge-code-00-index.md` (`v1.5.9`) and `2026-12-09-merge-code-00-index.md` (`v1.6.0` / `craft-libs` `v1.2.6`)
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
  [Control MCP improvement plan](mcp-improvement-plan.md),
  [Windows directory flush](pr-12339-windows-directory-flush.md),
  [Japanese font typography](japanese-font-typography-specification.md) and the
  [i18n fork catalogue](i18n-fork-japanese-catalog.md).
- Cross-repository: [craft-libs API breaking changes and fork adaptation](craft-libs-api-breaking-changes-and-fork-adaptation-guide.md),
  [craft-libs parallel management](craft-libs-parallel-management.md).
