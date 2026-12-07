# 2026-12-07 v1.5.8 Merge Documentation Index

This round re-syncs both `craft-libs` (`e17f3cd10c..55ce4428be`) and `photocraft` (`5f38b7ea0d..921d1e6072`) to upstream `main` (`behind = 0`), preserves all fork features alongside upstream's new Selection Brush (`Tool::SelectionBrush`) and panel/cursor/printing updates, retires temporary fork workarounds where upstream caught up (`LayerFilterBar` `#17660` outer bar replaced by `#21144` `LayersPanel::filter_enabled(false)`, `collect_board_content` replaced by `content_rects`, and custom UI icon-atlas wrappers replaced by upstream `Glyph`), and verifies every gate, suite, panic hunt, corpus, and release binary for `craft-libs v1.2.4` and `photocraft v1.5.8`.

## Document Map

| Document | Scope |
|---|---|
| `2026-12-07-v158-merge-code-00-index.md` | Round overview, commit graph, pin alignment, and verification summary |
| `2026-12-07-v158-merge-code-01-craft-libs.md` | `craft-libs` upstream sync (`e17f3cd10c..55ce4428be`), 1 conflict, 9 kept files, 1 repair (`086f04bd7f`), and 4-suite results |
| `2026-12-07-v158-merge-code-02-photocraft.md` | `photocraft` merge (`5f38b7ea0d..921d1e6072`), 17 conflicts, pin realignment, 3 repair commits, and 6-stage + cleanup results |
| `2026-12-07-v158-merge-code-03-upstream-inventory.md` | Inventory of upstream commits, dual-modified kept files, and cross-repo API/pin changes |
| `2026-12-07-v158-merge-code-04-upstream-code.md` | Code-level conflict resolutions, upstream triggers (`path:line`), and technical repair analysis |

## Repository States

| Repository | Prior Tag | Merge Commit | Verified Code `HEAD` | Release Tag |
|---|---|---|---|---|
| `craft-libs` | `v1.2.3` | `8ef65112247f` | `086f04bd7f` | `v1.2.4` |
| `photocraft` | `v1.5.7` | `19757ed53d6c` | `7a7d530e08` | `v1.5.8` |

## Commit Graph

- `craft-libs`: `e17f3cd10c` + upstream `55ce4428be` -> `8ef6511224` -> `086f04bd7f` -> `91d5639899` (`CHANGELOG.md`, `md/README.md`)
- `photocraft`: `5f38b7ea0d` + upstream `921d1e6072` -> `19757ed53d` -> `ee708d6702` -> `733bbf2eff` -> `7a7d530e08`

## Verification Totals

- **`craft-libs` (`086f04bd7f`)**:
  - `craftlibs_design_lint`: `29 passed, 0 skipped` (`58.41s`)
  - `craftlibs_fork_tests`: `5,357 passed + 135 craft-pages --features screen-testing --lib passed / 0 failed` (`326.48s`)
  - `craftlibs_clippy`: exit `0` (`--workspace --all-targets -- -D warnings`, `10.07s`)
  - `craftlibs_workspace_tests`: `25,535 passed (10 slow), 0 failed, 67 skipped` (`1,736.64s`)
  - Dual-modified kept files audited: `9` files differing from both parents (`dropped_upstream = 0`, `lost_fork = 0`)
- **`photocraft` (`7a7d530e08`)**:
  - `photocraft_gates`: exit `0` (`913.69s`), menu parity `672 of 672 menu items live (100.0%)`, `73` tools
  - `photocraft_targeted_tests`: `photocraft-engine-core` `4,375 passed (6 slow), 12 skipped` + `photocraft-ui-egui` `210 passed, 7,113 skipped` (`860.26s`)
  - `photocraft_workspace_tests`: `20,553 passed (6 slow, 1 flaky), 0 failed, 102 skipped` (`1,913.63s`; nextest `1,840.411s`)
  - `photocraft_panic_hunt`: `8 + 1` passed, `0` failed (`75.92s`)
  - `photocraft_test_corpus`: `--release --features corpus,heif` passed `35 + 1,330 + 1 + 239 + 782 + 701` across corpus targets, `0` failed (`1,572.22s`)
  - `photocraft_build_release`: `photocraft.exe` (`325,338,624 B`, `2620B8B093840CF7`), `photocraft.pdb` (`23,375,872 B`, `0FB842C6492C694E`), `photocraft-cli.exe` (`142,197,248 B`, `72F040D31D673D42`), `photocraft_cli.pdb` (`11,497,472 B`, `94D601E2C0D3706C`) (`2,116.67s`, `4/4` backup match, `photocraft-cli 0.24.2 (dev build, 7a7d530e0)`, smoke `EXITED: 0`)
  - `photocraft_cleanup` (`product_guard.ps1`): `4/4` equal to backup, `0` leftovers, `photocraft target: 73.4 GB -> 0.77 GB`, `craft-libs target: 26.99 GB -> 0.0 GB`, `D: free: 250.29 GB -> 331.01 GB`

## Pin Alignment

| Dependency | Revision | Source |
|---|---|---|
| `craft-libs` (`99` lock entries / `44+2` manifest refs) | `086f04bd7fa25789f6d1a50c729b8c1e677e2b16` | `ussoewwin/craft-libs` |
| `egui` (`craft::egui_fork::REV`, 14 patches) | `6efc317490d9aaac118cd7a2bc9471b0a2eca96d` | `storytold/egui` |
| `winit` | `3fd7ae64762f82a73b78bd24f453f82c4291067d` | `ussoewwin/craft-libs` |
