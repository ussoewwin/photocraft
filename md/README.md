# Photocraft Documentation Index

This directory holds the round documents (one set per upstream sync), the fork's feature
specifications, and the procedures that keep the two repositories in step.

## Current state (2026-12-05, `v1.5.6`)

| Item | Value |
|---|---|
| Release | `v1.5.6`, tag `afdf273b1b` on `526f965a6d` |
| Verified code | `5a9eb99bb5` (release notes and the round documents are the only commits after it) |
| Upstream `photocraft` merged | `48be1a73a0..f70dc2b6f6` (133 commits) at merge `c2edfabefb` (110 files, +4,028 / -436) |
| `craft-libs` merged | upstream `d056a1a1f9` (21 commits) at `bd781e62f8` |
| `craft-libs` pins | 44 references to `ussoewwin/craft-libs` `bd781e62f8` |
| `egui` | `399fc6e0ea65059e37de680f11ebbd177bf7d4ff` (= `craft::egui_fork::REV`) |
| `winit` | `3fd7ae64762f82a73b78bd24f453f82c4291067d` |
| Menu wiring | `671 of 671` live (`100.0%`) |
| Behind upstream | 0 in both repositories |

### Verified suites (all exit 0)

| Stage | Commit | Result |
|---|---|---|
| `photocraft_gates` | `5a9eb99bb5` | 9/9 steps, `98.33s` |
| `photocraft_targeted_tests` | `5a9eb99bb5` | `4250 passed` + `179 passed`, `423.19s` |
| `photocraft_workspace_tests` | `5a9eb99bb5` | `19677 passed (5 slow, 1 flaky)`, 102 skipped, `1581.25s` |
| `photocraft_panic_hunt` | `5a9eb99bb5` | exit 0, `20.32s` |
| `photocraft_test_corpus` | `5a9eb99bb5` | `700 passed` (io it), `81.79s` |
| `photocraft_build_release` | `5a9eb99bb5` | 4/4 products, smoke `EXITED: 0`, `1600.69s` |
| `craftlibs_*` (4 suites) | `bd781e62f8` | `28 / 4836 / 129 / 22860` passed, `2467.49s` |

Products: `photocraft.exe` 320,222,208 B `4C19316D41B427BC`; `photocraft.pdb` 23,220,224 B
`BCC4B6D881F80B27`; `photocraft-cli.exe` 141,607,936 B `237F608DC054E99D`;
`photocraft_cli.pdb` 11,456,512 B `041DCA566707E4F2`; `photocraft-cli 0.23.1 (dev build, 5a9eb99bb)`.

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

- 2026-12-05: `2026-12-05-merge-code-00-index.md` (this round, `v1.5.6`)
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
