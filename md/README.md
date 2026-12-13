# Photocraft Documentation Index

This directory holds the round documents (one set per upstream sync), the fork's feature
specifications, and the procedures that keep the two repositories in step.

## Current state (2026-12-13, `v1.6.3` + post-release `8eff91c6b9`)

| Item | Value |
|---|---|
| Release | `v1.6.3` (`a93b07bbb0` + `1d5a8e252d` + post-release fork addition `8eff91c6b9`) |
| Verified code | `8eff91c6b9` (`fix(ui-egui): prune missing files from recent list on NotFound open failure`) |
| Upstream `photocraft` merged | `dd5bf443c1..6f2c920b2f` (`777` commits, `469` non-merge) at merge `bdb0c0ce46` (`519` files changed, `+30,253 / -1,936`) |
| `craft-libs` merged | upstream `112cb2c596..bb100acc47` (`693` commits, `409` non-merge, `566` files, `+32,056 / -2,535`) at `4647d76758` (`v1.2.9`, changelog on `774635b54a`) |
| `craft-libs` pins | `107` `Cargo.lock` entries / `46+2` manifest refs to `ussoewwin/craft-libs` `4647d76758fe96ed4e97ddeba1f3576cfb56a662` |
| `egui` | `131f0f905fe8836407e92f2d7a3628133e2bcb6e` (`= craft::egui_fork::REV`, 14 patches) |
| `winit` | `60d49bec0ab21a0f085dd0f89587771d42fdeda4` |
| Menu wiring & tools | `672 of 672` live (`100.0%`), `73` tools |
| Behind upstream at merge | 0 in both repositories (`craft-libs` `bb100acc47`, `photocraft` `6f2c920b2f`) |

### Verified suites (all exit 0)

| Stage | Commit | Result |
|---|---|---|
| `photocraft_gates` | `8eff91c6b9` | exit 0, `4,063.9s` |
| `photocraft_targeted_tests` | `8eff91c6b9` | `4,785 passed (6 slow), 12 skipped` + `275 passed`, `1,816.35s` |
| `photocraft_workspace_tests` | `8eff91c6b9` | `22,824 passed (6 slow, 1 flaky), 102 skipped, 0 failed`, `6,975.43s` |
| `photocraft_panic_hunt` | `8eff91c6b9` | `8 passed, 0 failed, 1 filtered out`, `118.53s` |
| `photocraft_test_corpus` | `8eff91c6b9` | `1 + 38 + 1,379 + 1 + 274 + 799 + 716` (`3,208` passed, `0` failed), `2,410.72s` |
| `photocraft_build_release` | `8eff91c6b9` | 4/4 products match backup, smoke `WINDOW: PhotoCraft`, `3,473.60s` |
| `craftlibs_*` (4 suites) | `4647d76758` | `103 / 6,301 + 162 / exit 0 / 29,138` passed, `4,110.7s` |

Products: `photocraft.exe` 344,673,792 B `D4ACBF9D78DD6291`; `photocraft.pdb` 24,301,568 B
`535D84783C3275EB`; `photocraft-cli.exe` 146,512,384 B `59FD511ECB903390`;
`photocraft_cli.pdb` 11,694,080 B `E21C58B0486A22ED`; `photocraft-cli 0.24.6 (dev build, 8eff91c6b)`.

Note on upstream convergence (`v1.5.7`–`v1.5.9` / `craft-libs v1.2.3`–`v1.2.5`): `craft-libs`
retired its temporary `os_reported` filter in `crates/ui-contract/src/runtime/windows.rs`
(`8f00aad601`) and follows upstream `follow_touch` / `injected::held_button`; in `photocraft`,
`crates/io/src/lib.rs` releases `psd_gate::AdmissionGuard` before `text_import::prepare`
(`0c0b0729d1`), `crates/ui-egui/src/panels/layers.rs` (`7a7d530e08`) retires the fork's `#17660`
outer `LayerFilterBar` workaround, `apps/photocraft/tests/windows_delay_loads.rs` aligns with dynamic `windows.data.pdf.dll` resolution in `craft-libs` `winprint`, and in `v1.5.9` (`512975e9a1` / `1e336bf9d5`) `photocraft` retires the fork's `#11837` `QuickSelection` workaround (`quick_selection_mode_bar_tests.rs`, `panels/options_bar/selection.rs::quick_selection_segments`, `tool_feedback::bar_mode`, `PaintTool`/`PaintState` `InsideSelectionDrag` wiring, `ToolOptions::quick_selection_mode: u8`) in favor of upstream `#12925` (`QuickSelectionMode`, `retouch_ui::bar::select::quick_mode`, `retouch_ui::finish_stroke_with`, `quick_selection_mode_tests.rs`), adapts Define Custom Shape row pairing to upstream `craft-libs` `Row::new().fill()` inside `show_across`, and updates 6 UI tests for `ZoomDrag::START = 12.0`, `ZoomScheme::PHOTOSHOP`, `EDGE_REVEAL_STRIP = 10.0`, `cmd_move_cursor`, and floated `Info` panel hints.

In Group 4 (`Toolbar`), fork `Tool::Sam3Select` sits beside upstream `Tool::SelectionBrush` (`73` tools total), while `Tool::QuickSelection` follows upstream `#12925` (`QuickSelectionMode`, empty-selection `New` semantics, and inside-selection click/drag in `retouch_ui.rs`) and keeps only the minimal bar-linked `BrushCursor::badge` / `cursor_policy::quick_selection_badge` extension (`tools/brush_cursor.rs:340-382`, `cursor_policy.rs:75-85`) distinct from `Tool::SelectionBrush`'s `ring.marked`.

Note on upstream convergence (`v1.6.3`, `2971165f9d`): upstream `crates/ui-egui/src/panels/layer_transfer.rs` now aggregates pointer state across `ViewportId::ROOT` and all floating viewports via `pointer_status` / `retire_released_viewports` / `prepared_target`, so `crates/ui-egui/src/canvas/document_windows.rs` (`extra_windows`) retires its per-window `crate::layer_transfer::finish(app, ui.ctx())` call and `panel_transfer` sets `viewport: egui::ViewportId::ROOT` while keeping the `t.viewport != ctx.viewport_id()` guard for Move-tool transfers.

Note on post-`v1.6.3` fork enhancement (`8eff91c6b9`): opening a listed recent file whose path no longer exists on disk (`std::io::ErrorKind::NotFound`) now calls `PhotocraftApp::prune_missing_recent` (`crates/ui-egui/src/app/files.rs:51`) from both synchronous (`crates/ui-egui/src/file_open.rs:358`) and background (`crates/ui-egui/src/jobs_ui.rs:724`) open-failure paths, removing it from `ui.recent_files`, `prefs.file_handling.recent_files`, and `thumbnail_cache` while leaving existing unreadable files listed. See [Missing recent-file auto-pruning](prune-missing-recent-files.md).

### Fork markers still required after a merge (7)

`command_ids_sam3_lama`, `localized_fonts_ui`, `move_tool_pick_cmds`,
`windows_dir_flush`, `single_instance_refused`, `lama_cleaner_engine_paint`,
`lama_cleaner_plugin`. Two earlier markers have been retired: `localized_fonts_text` (2026-12-05, `crates/text/src/fonts.rs` matches upstream) and `quick_selection_mode` (2026-12-09 `v1.5.9`, superseded by upstream `#12925` `QuickSelectionMode`).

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
  [Windows directory flush](pr-12339-windows-directory-flush.md),
  [Japanese font typography](japanese-font-typography-specification.md) and the
  [i18n fork catalogue](i18n-fork-japanese-catalog.md).
- Cross-repository: [craft-libs API breaking changes and fork adaptation](craft-libs-api-breaking-changes-and-fork-adaptation-guide.md),
  [craft-libs parallel management](craft-libs-parallel-management.md).
