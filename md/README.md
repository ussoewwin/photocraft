# Photocraft Documentation Index

This directory holds the round documents (one set per upstream sync), the fork's feature
specifications, and the procedures that keep the two repositories in step.

## Current state (2026-12-11, `v1.6.2`)

| Item | Value |
|---|---|
| Release | `v1.6.2` (`CHANGELOG.md` and `md/` docs committed on top of verified code `a62c9a1c9d`) |
| Verified code | `a62c9a1c9d` (`CHANGELOG.md` and `md/` documents follow; upstream `main` stood at `dd5bf443c1`, already contained in `59139499bf`, behind 0 at round start) |
| Last upstream `photocraft` merge | `da0bdc938d..dd5bf443c1` at `59139499bf` (`v1.6.1`, behind 0) |
| `craft-libs` merged | upstream `775747491d..112cb2c596` (`205` commits, `105` non-merge, `156` files, `+5,259 / -458`) at `0b16064e66` (`v1.2.8`, changelog on `f9e5025593`) |
| `craft-libs` pins | `106` `Cargo.lock` entries / `46+2` manifest refs to `ussoewwin/craft-libs` `0b16064e66348dc0ca3300d49e27861e69e86e76` |
| `egui` | `c81dc5608eb54a4c3ab3894ac1bc4401a1c1befe` (`= craft::egui_fork::REV`, 14 patches) |
| `winit` | `e5ef8d206d4534296b198ea1299011910e785874` |
| Menu wiring & tools | `672 of 672` live (`100.0%`), `73` tools |
| Behind upstream at publication | `15` (`photocraft` frozen `dd5bf443c1`), `128` (`craft-libs` frozen `112cb2c596`) |

### Verified suites (all exit 0)

| Stage | Commit | Result |
|---|---|---|
| `photocraft_gates` | `a62c9a1c9d` | exit 0 (parity `672/672` live), `998.88s` |
| `photocraft_targeted_tests` | `a62c9a1c9d` | `4,670 + 252 passed, 0 failed`, `1,244.64s` |
| `photocraft_workspace_tests` | `a62c9a1c9d` | `22,148 passed (6 slow, 1 flaky), 102 skipped, 0 failed`, `3,641.91s` |
| `photocraft_panic_hunt` | `a62c9a1c9d` | exit 0, `167.86s` |
| `photocraft_test_corpus` | `a62c9a1c9d` | exit 0 (`--release --features corpus,heif`), `1,786.46s` |
| `photocraft_build_release` | `a62c9a1c9d` | 4/4 products match backup, smoke `WINDOW: *ComfyUI_16432.png — PhotoCraft`, `2,387.24s` |
| `craftlibs_*` (4 suites) | `0b16064e66` | `103 / 6,158 (2 skipped) / exit 0 / 28,741 (79 skipped)` passed, `2,976.7s` |

Products: `photocraft.exe` 342,131,712 B `B8CCC0909AEC2559`; `photocraft.pdb` 24,186,880 B
`E5949082A751B59B`; `photocraft-cli.exe` 146,109,440 B `C340B5BC2D1B2401`;
`photocraft_cli.pdb` 11,669,504 B `BC67BD8359A6FB42`; `photocraft-cli 0.24.6 (dev build, a62c9a1c9)`.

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
  [Windows directory flush](pr-12339-windows-directory-flush.md),
  [Japanese font typography](japanese-font-typography-specification.md) and the
  [i18n fork catalogue](i18n-fork-japanese-catalog.md).
- Cross-repository: [craft-libs API breaking changes and fork adaptation](craft-libs-api-breaking-changes-and-fork-adaptation-guide.md),
  [craft-libs parallel management](craft-libs-parallel-management.md).
