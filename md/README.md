# Photocraft Documentation Index

This directory holds the round documents (one set per upstream sync), the fork's feature
specifications, and the procedures that keep the two repositories in step.

## Current state (2026-12-07, `v1.5.8`)

| Item | Value |
|---|---|
| Release | `v1.5.8`, tag `aa7b638bef` on `7ff281a7f3` |
| Verified code | `7a7d530e08` (`CHANGELOG.md` and `md/` documents are the only commits after it) |
| Upstream `photocraft` merged | `5f38b7ea0d..921d1e6072` (`408` commits, `204` non-merge) at merge `19757ed53d` (`230 files changed, 11,126 insertions(+), 1,669 deletions(-)`) |
| `craft-libs` merged | upstream `55ce4428be` (`500` commits, `292` non-merge) at `086f04bd7f` (`v1.2.4`) |
| `craft-libs` pins | `99` `Cargo.lock` entries / `44+2` manifest refs to `ussoewwin/craft-libs` `086f04bd7f` |
| `egui` | `6efc317490d9aaac118cd7a2bc9471b0a2eca96d` (= `craft::egui_fork::REV`) |
| `winit` | `3fd7ae64762f82a73b78bd24f453f82c4291067d` |
| Menu wiring & tools | `672 of 672` live (`100.0%`), `73` tools |
| Behind upstream | 0 in both repositories |

### Verified suites (all exit 0)

| Stage | Commit | Result |
|---|---|---|
| `photocraft_gates` | `7a7d530e08` | exit 0, `913.69s` |
| `photocraft_targeted_tests` | `7a7d530e08` | `4,375 passed (6 slow), 12 skipped` + `210 passed, 7,113 skipped`, `860.26s` |
| `photocraft_workspace_tests` | `7a7d530e08` | `20,553 passed (6 slow, 1 flaky), 0 failed`, 102 skipped, `1,913.63s` |
| `photocraft_panic_hunt` | `7a7d530e08` | `8 + 1` passed, `0 failed`, `75.92s` |
| `photocraft_test_corpus` | `7a7d530e08` | `35 + 1,330 + 1 + 239 + 782 + 701 passed, 0 failed`, `1,572.22s` |
| `photocraft_build_release` | `7a7d530e08` | 4/4 products, smoke `EXITED: 0`, `2,116.67s` |
| `craftlibs_*` (4 suites) | `086f04bd7f` | `29 / 5,357 + 135 / exit 0 / 25,535` passed, `2,131.60s` |

Products: `photocraft.exe` 325,338,624 B `2620B8B093840CF7`; `photocraft.pdb` 23,375,872 B
`0FB842C6492C694E`; `photocraft-cli.exe` 142,197,248 B `72F040D31D673D42`;
`photocraft_cli.pdb` 11,497,472 B `94D601E2C0D3706C`; `photocraft-cli 0.24.2 (dev build, 7a7d530e0)`.

Note on upstream convergence (`v1.5.7`–`v1.5.8` / `craft-libs v1.2.3`–`v1.2.4`): `craft-libs`
retired its temporary `os_reported` filter in `crates/ui-contract/src/runtime/windows.rs`
(`8f00aad601`) and follows upstream `follow_touch` / `injected::held_button`; in `photocraft`,
`crates/io/src/lib.rs` releases `psd_gate::AdmissionGuard` before `text_import::prepare`
(`0c0b0729d1`), `crates/ui-egui/src/panels/layers.rs` (`7a7d530e08`) retires the fork's `#17660`
outer `LayerFilterBar` workaround now that upstream `#21144` renders the greyed bar inside
`LayersPanel` (`filter_enabled(false)`), `apps/photocraft/tests/windows_delay_loads.rs` (`7a7d530e08`) aligns with dynamic `windows.data.pdf.dll` resolution in `craft-libs` `winprint` (`32fb22de8c`), and `artboard_tool.rs` / `tool_presets_row_icon_tests.rs` / `toolbar_quick_mask_icon_tests.rs` adopt upstream `content_rects` and `Glyph` directly.

In Group 4 (`Toolbar`), fork `Tool::Sam3Select` now sits beside upstream `Tool::SelectionBrush` (`73` tools total), while [cursor_policy.rs](file:///D:/USERFILES/GitHub/photocraft/crates/ui-egui/src/canvas/cursor_policy.rs) and [brush_cursor.rs](file:///D:/USERFILES/GitHub/photocraft/crates/ui-egui/src/tools/brush_cursor.rs) keep fork `#11837` New/Add/Subtract `BrushCursor::badge` behavior for `Tool::QuickSelection` distinct from `Tool::SelectionBrush`'s ring-only `ring.marked` badge.

### Fork markers still required after a merge (8)

`command_ids_sam3_lama`, `quick_selection_mode`, `localized_fonts_ui`, `move_tool_pick_cmds`,
`windows_dir_flush`, `single_instance_refused`, `lama_cleaner_engine_paint`,
`lama_cleaner_plugin`. The ninth marker, `localized_fonts_text`, was retired on 2026-12-05:
`crates/text/src/fonts.rs` and its test are now identical to upstream (`0` lines of diff), so that
capability is the official implementation and the fork keeps no copy or guard for it.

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
  [Quick Selection mode buttons](pr-11837-quick-selection-mode-buttons.md),
  [Move tool cross-document transfer](pr-11971-move-tool-cross-document-transfer.md),
  [Windows directory flush](pr-12339-windows-directory-flush.md),
  [Japanese font typography](japanese-font-typography-specification.md) and the
  [i18n fork catalogue](i18n-fork-japanese-catalog.md).
- Cross-repository: [craft-libs API breaking changes and fork adaptation](craft-libs-api-breaking-changes-and-fork-adaptation-guide.md),
  [craft-libs parallel management](craft-libs-parallel-management.md).
