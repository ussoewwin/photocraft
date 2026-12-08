# 2026-12-09 v1.5.9 Merge Documentation Index

This round re-syncs both `craft-libs` (`d22f2af094..4583f8d7b6`) and `photocraft` (`6e4738d463..892970771c`) to upstream `main` (`behind = 0` at merge time), preserves all fork capabilities (SAM 3 selection, LaMa Cleaner, Japanese font UI typography, Move cross-document transfer, Windows dir flush, single-instance guard, update-check opt-out, custom `cargo` safety gates), retires the fork's superseded `#11837` `QuickSelection` implementation in favor of upstream `#12925` `QuickSelectionMode`, adapts 7 UI/dialog/zoom/cursor tests & Define Custom Shape row pairing to upstream `craft-libs` `v1.2.5`, and verifies all 6 `photocraft_all` pipeline stages plus `product_guard.ps1` cleanup.

## Document Map

| Document | Scope |
|---|---|
| `2026-12-09-v159-merge-code-00-index.md` | Round overview, commit graph, pin alignment, and verification summary |
| `2026-12-09-v159-merge-code-01-craft-libs.md` | `craft-libs` upstream sync (`d22f2af094..4583f8d7b6`), 3 conflicts, 31 kept files, 2 repair commits, `v1.2.5` release |
| `2026-12-09-v159-merge-code-02-photocraft.md` | `photocraft` merge (`6e4738d463..892970771c`), 22 conflicts, 38 kept files, 4 repair commits, 6-stage + cleanup results |
| `2026-12-09-v159-merge-code-03-upstream-inventory.md` | Inventory of upstream commit ranges (`2,475` / `916`), dual-modified files, retired `#11837` workaround, cross-repo API changes |
| `2026-12-09-v159-merge-code-04-upstream-code.md` | Code-level conflict triggers (`path:line`), upstream quotes, and technical repair analysis |

## Repository States

| Repository | Prior Tag | Merge Commit | Verified Code `HEAD` | Release Tag |
|---|---|---|---|---|
| `craft-libs` | `v1.2.4` | `28c66e846325` | `b850473458` | `v1.2.5` (on `cf4fca5ab9`, tag obj `5b0816ffe2`) |
| `photocraft` | `v1.5.8` | `512975e9a114` | `1e336bf9d5` | `v1.5.9` |

## Commit Graph

- `craft-libs`: `d22f2af094` + upstream `4583f8d7b6` -> `28c66e8463` -> `ae4b72bd6f` -> `b850473458` -> `cf4fca5ab9` (`CHANGELOG.md`, `md/`, tagged `v1.2.5`)
- `photocraft`: `6e4738d463` + upstream `892970771c` -> `512975e9a1` -> `79a38feffa` -> `767101e3ef` -> `5eea8c9192` -> `1e336bf9d5`

## Verification Totals

- **`craft-libs` (`b850473458`)**:
  - `craftlibs_design_lint`: `29 passed, 0 skipped` (`58.42s`)
  - `craftlibs_fork_tests`: `5,935 passed, 2 skipped` + `148 craft-pages --features screen-testing --lib passed / 0 failed` (`485.3s`)
  - `craftlibs_clippy`: exit `0` (`--workspace --all-targets -- -D warnings`, `10.71s`)
  - `craftlibs_workspace_tests`: `27,617 passed (9 slow), 0 failed, 78 skipped` (`2,576.73s`)
  - Dual-modified kept files audited: `31` files differing from both parents (`3` conflicts resolved)
- **`photocraft` (`1e336bf9d5`)**:
  - `photocraft_gates`: exit `0` (`617.52s`), menu parity `672 of 672 menu items live (100.0%)`, `73` tools
  - `photocraft_targeted_tests`: `photocraft-engine-core` `4,493 passed (6 slow), 12 skipped` + `photocraft-ui-egui` `250 passed, 7,447 skipped` (`482.14s`)
  - `photocraft_workspace_tests`: `21,138 passed (6 slow, 1 flaky), 0 failed, 102 skipped` (`2,307.72s`)
  - `photocraft_panic_hunt`: `8` passed, `0` failed, `1` filtered out (`85.55s`)
  - `photocraft_test_corpus`: `--release --features corpus,heif` passed `8 + 1 + 35 + 1,330 + 1 (8 ignored) + 239 + 785 (2 ignored) + 703 (11 ignored)` across corpus targets (`3,102` passed, `0` failed, `1,488.33s`)
  - `photocraft_build_release`: `photocraft.exe` (`333,325,312 B`, `042FEEB558A1015B`), `photocraft.pdb` (`23,736,320 B`, `2AA0A50457D90C54`), `photocraft-cli.exe` (`143,710,208 B`, `39AF75771B251549`), `photocraft_cli.pdb` (`11,587,584 B`, `B1A3A133E2B04C9D`) (`1,943.64s`, `4/4` backup match, `photocraft-cli 0.24.3 (dev build, 1e336bf9d)`, smoke `WINDOW: PhotoCraft`)
  - `photocraft_cleanup` (`product_guard.ps1`): `4/4` equal to backup, `0` leftovers, `photocraft target: 150.1 GB -> 0.78 GB`, `craft-libs target: 43.34 GB -> 0.0 GB`, `D: free: 141.46 GB -> 314.87 GB` (`+173.41 GB`)

## Pin Alignment

| Dependency | Revision | Source |
|---|---|---|
| `craft-libs` (`103` lock entries / `44+2` manifest refs) | `b850473458a59b75d7209d9d40819e4aa386950d` | `ussoewwin/craft-libs` (`v1.2.5`) |
| `egui` (`craft::egui_fork::REV`, 14 patches) | `c4550042e06a4bb43b2c453464b21e247e295dff` | `storytold/egui` |
| `winit` | `3fd7ae64762f82a73b78bd24f453f82c4291067d` | `ussoewwin/craft-libs` |
