# Photocraft Documentation Index

This directory holds the round documents (one set per upstream sync), the fork's feature
specifications, and the procedures that keep the two repositories in step.

## Current state (2026-12-07, `v1.5.7`)

| Item | Value |
|---|---|
| Release | `v1.5.7`, tag `9cf5a2e6f7` on `c752d62cb4` |
| Verified code | `0c0b0729d1` (`CHANGELOG.md` and `md/` documents are the only commits after it) |
| Upstream `photocraft` merged | `914cf666d9..418946bfbb` (720 commits, 421 non-merge) at merge `8c0b2de3f1` (441 files, +28,872 / -1,858) |
| `craft-libs` merged | upstream `bccf5694d9` (1,011 commits, 572 non-merge) at `8f00aad601` (`v1.2.3`) |
| `craft-libs` pins | `98` `Cargo.lock` entries / `44+2` manifest refs to `ussoewwin/craft-libs` `8f00aad601` |
| `egui` | `f587623d46802985d60616a8fe0137913e8f16c9` (= `craft::egui_fork::REV`) |
| `winit` | `3fd7ae64762f82a73b78bd24f453f82c4291067d` |
| Menu wiring | `671 of 671` live (`100.0%`) |
| Behind upstream | 0 in both repositories |

### Verified suites (all exit 0)

| Stage | Commit | Result |
|---|---|---|
| `photocraft_gates` | `0c0b0729d1` | exit 0, `673.56s` |
| `photocraft_targeted_tests` | `0c0b0729d1` | `4,361 passed (5 slow), 12 skipped` + `210 passed, 6,959 skipped`, `689.1s` |
| `photocraft_workspace_tests` | `0c0b0729d1` | `20,289 passed (5 slow), 0 failed`, 102 skipped, `2,060.27s` |
| `photocraft_panic_hunt` | `0c0b0729d1` | `8 passed, 0 failed`, `57.31s` |
| `photocraft_test_corpus` | `0c0b0729d1` | `1 + 35 + 1,326 + 1 + 229 + 782 + 700 passed, 0 failed`, `1,218.95s` |
| `photocraft_build_release` | `0c0b0729d1` | 4/4 products, smoke `WINDOW: PhotoCraft`, `1,926.65s` |
| `craftlibs_*` (4 suites) | `8f00aad601` | `29 / 5,246 + 132 / exit 0 / 24,946` passed, `3,400s` |

Products: `photocraft.exe` 324,107,776 B `09559260990958C3`; `photocraft.pdb` 23,375,872 B
`141FFAF54F818235`; `photocraft-cli.exe` 142,048,256 B `5A70E05ECBAAB396`;
`photocraft_cli.pdb` 11,464,704 B `E6660FE4B2484FCD`; `photocraft-cli 0.24.1 (dev build, 0c0b0729d)`.

Note on upstream convergence (`v1.5.7` / `craft-libs v1.2.3`): `craft-libs` retired its temporary
`os_reported` filter in `crates/ui-contract/src/runtime/windows.rs` (`8f00aad601`) and follows
upstream's `follow_touch` / `injected::held_button` implementation directly; in `photocraft`,
`crates/io/src/lib.rs` releases `psd_gate::AdmissionGuard` before `text_import::prepare`
(`0c0b0729d1`) so concurrent no-type PSD imports do not contend with a held text engine.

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

- 2026-12-07: `2026-12-07-merge-code-00-index.md` (this round, `v1.5.7`)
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
