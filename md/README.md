# Photocraft Documentation Index

This directory holds the round documents (one set per upstream sync), the fork's feature
specifications, and the procedures that keep the two repositories in step.

## Current state (2026-12-09, `v1.5.9`)

| Item | Value |
|---|---|
| Release | `v1.5.9` (`CHANGELOG.md` and `md/` docs committed on top of verified code `1e336bf9d5`) |
| Verified code | `1e336bf9d5` (`CHANGELOG.md` and `md/` documents are the only commit after it) |
| Upstream `photocraft` merged | `6e4738d463..892970771c` (`916` commits, `517` non-merge) at merge `512975e9a1` (`391 files changed, +25,236 / -2,399`) |
| `craft-libs` merged | upstream `d22f2af094..4583f8d7b6` (`2,475` commits, `1,585` non-merge) at `b850473458` (`v1.2.5`, docs/tag on `cf4fca5ab9`) |
| `craft-libs` pins | `103` `Cargo.lock` entries / `44+2` manifest refs to `ussoewwin/craft-libs` `b850473458a59b75d7209d9d40819e4aa386950d` |
| `egui` | `c4550042e06a4bb43b2c453464b21e247e295dff` (`= craft::egui_fork::REV`, 14 patches) |
| `winit` | `3fd7ae64762f82a73b78bd24f453f82c4291067d` |
| Menu wiring & tools | `672 of 672` live (`100.0%`), `73` tools |
| Behind upstream at merge | 0 in both repositories (`craft-libs` `4583f8d7b6`, `photocraft` `892970771c`) |

### Verified suites (all exit 0)

| Stage | Commit | Result |
|---|---|---|
| `photocraft_gates` | `1e336bf9d5` | exit 0, `617.52s` |
| `photocraft_targeted_tests` | `1e336bf9d5` | `4,493 passed (6 slow), 12 skipped` + `250 passed, 7,447 skipped`, `482.14s` |
| `photocraft_workspace_tests` | `1e336bf9d5` | `21,138 passed (6 slow, 1 flaky), 0 failed`, 102 skipped, `2,307.72s` |
| `photocraft_panic_hunt` | `1e336bf9d5` | `8 passed, 0 failed, 1 filtered out`, `85.55s` |
| `photocraft_test_corpus` | `1e336bf9d5` | `8 + 1 + 35 + 1,330 + 1 (8 ignored) + 239 + 785 (2 ignored) + 703 (11 ignored)` (`3,102` passed, `0` failed), `1,488.33s` |
| `photocraft_build_release` | `1e336bf9d5` | 4/4 products match backup, smoke `WINDOW: PhotoCraft`, `1,943.64s` |
| `craftlibs_*` (4 suites) | `b850473458` | `29 / 5,935 + 148 / exit 0 / 27,617` passed, `3,130.76s` |

Products: `photocraft.exe` 333,325,312 B `042FEEB558A1015B`; `photocraft.pdb` 23,736,320 B
`2AA0A50457D90C54`; `photocraft-cli.exe` 143,710,208 B `39AF75771B251549`;
`photocraft_cli.pdb` 11,587,584 B `B1A3A133E2B04C9D`; `photocraft-cli 0.24.3 (dev build, 1e336bf9d)`.

Note on upstream convergence (`v1.5.7`–`v1.5.9` / `craft-libs v1.2.3`–`v1.2.5`): `craft-libs`
retired its temporary `os_reported` filter in `crates/ui-contract/src/runtime/windows.rs`
(`8f00aad601`) and follows upstream `follow_touch` / `injected::held_button`; in `photocraft`,
`crates/io/src/lib.rs` releases `psd_gate::AdmissionGuard` before `text_import::prepare`
(`0c0b0729d1`), `crates/ui-egui/src/panels/layers.rs` (`7a7d530e08`) retires the fork's `#17660`
outer `LayerFilterBar` workaround, `apps/photocraft/tests/windows_delay_loads.rs` aligns with dynamic `windows.data.pdf.dll` resolution in `craft-libs` `winprint`, and in `v1.5.9` (`512975e9a1` / `1e336bf9d5`) `photocraft` retires the fork's `#11837` `QuickSelection` workaround (`quick_selection_mode_bar_tests.rs`, `panels/options_bar/selection.rs::quick_selection_segments`, `tool_feedback::bar_mode`, `PaintTool`/`PaintState` `InsideSelectionDrag` wiring, `ToolOptions::quick_selection_mode: u8`) in favor of upstream `#12925` (`QuickSelectionMode`, `retouch_ui::bar::select::quick_mode`, `retouch_ui::finish_stroke_with`, `quick_selection_mode_tests.rs`), adapts Define Custom Shape row pairing to upstream `craft-libs` `Row::new().fill()` inside `show_across`, and updates 6 UI tests for `ZoomDrag::START = 12.0`, `ZoomScheme::PHOTOSHOP`, `EDGE_REVEAL_STRIP = 10.0`, `cmd_move_cursor`, and floated `Info` panel hints.

In Group 4 (`Toolbar`), fork `Tool::Sam3Select` sits beside upstream `Tool::SelectionBrush` (`73` tools total), while `Tool::QuickSelection` follows upstream `#12925` (`QuickSelectionMode`, empty-selection `New` semantics, and inside-selection click/drag in `retouch_ui.rs`) and keeps only the minimal bar-linked `BrushCursor::badge` / `cursor_policy::quick_selection_badge` extension (`tools/brush_cursor.rs:340-382`, `cursor_policy.rs:75-85`) distinct from `Tool::SelectionBrush`'s `ring.marked`.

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
  [Windows directory flush](pr-12339-windows-directory-flush.md),
  [Japanese font typography](japanese-font-typography-specification.md) and the
  [i18n fork catalogue](i18n-fork-japanese-catalog.md).
- Cross-repository: [craft-libs API breaking changes and fork adaptation](craft-libs-api-breaking-changes-and-fork-adaptation-guide.md),
  [craft-libs parallel management](craft-libs-parallel-management.md).
