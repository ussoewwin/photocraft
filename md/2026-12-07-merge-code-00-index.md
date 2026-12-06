# 2026-12-07 v1.5.7 Merge Documentation Index

This round re-syncs both `craft-libs` and `photocraft` to upstream `main` (`behind = 0`), preserves every fork capability across dual-modified files, resolves every post-merge compile, UI layout, icon-atlas, artboard, and concurrent PSD/text lock issue without weakening any test, and verifies every gate, corpus, panic hunt, and release binary before publishing `craft-libs v1.2.3` and `photocraft v1.5.7`.

## Document Map

| Document | Scope |
|---|---|
| `2026-12-07-merge-code-00-index.md` | Round overview, commit graph, pin alignment, and verification summary |
| `2026-12-07-merge-code-01-craft-libs.md` | `craft-libs` upstream sync (`7553bf9a80..bccf5694d9`), 6 conflicts, 21 kept files, 2 repairs, and 4-suite results |
| `2026-12-07-merge-code-02-photocraft.md` | `photocraft` merge (`914cf666d9..418946bfbb`), 8 conflicts, pin realignment, 5 repair commits, and 6-stage + cleanup results |
| `2026-12-07-merge-code-03-upstream-inventory.md` | Inventory of upstream commits, dual-modified kept files, and cross-repo API/pin changes |
| `2026-12-07-merge-code-04-upstream-code.md` | Code-level conflict resolutions, upstream triggers (`path:line`), and technical repair analysis |

## Repository States

| Repository | Prior Tag | Merge Commit | Verified Code `HEAD` | Release Tag |
|---|---|---|---|---|
| `craft-libs` | `v1.2.2` | `a9619090c014` | `8f00aad601` | `v1.2.3` |
| `photocraft` | `v1.5.6` | `8c0b2de3f158` | `0c0b0729d1` | `v1.5.7` |

## Commit Graph

- `craft-libs`: `7553bf9a80` + upstream `bccf5694d9` -> `a9619090c0` -> `6ffe1cfb8c` -> `8f00aad601` -> `68a87eb30d` (changelog)
- `photocraft`: `914cf666d9` + upstream `418946bfbb` -> `8c0b2de3f1` -> `a2a2258892` -> `38a115ff2a` -> `35731791ff` -> `4e169547fc` -> `0c0b0729d1`

## Verification Totals

- **`craft-libs` (`8f00aad601`)**:
  - `craftlibs_design_lint`: `29 passed / 0 failed` (`56.68s`)
  - `craftlibs_fork_tests`: `5,246 passed + 132 craft-pages --features screen-testing --lib passed / 0 failed` (`491.99s`)
  - `craftlibs_clippy`: exit `0` (`288.26s`)
  - `craftlibs_workspace_tests`: `24,946 passed / 0 failed / 67 skipped` (`2,562.85s`)
  - Dual-modified kept files audited: `21` files differing from both parents (`dropped_upstream = 0`, `lost_fork = 0`)
- **`photocraft` (`0c0b0729d1`)**:
  - `photocraft_gates`: exit `0` (`673.56s`), menu parity `671 of 671 menu items live (100.0%)`
  - `photocraft_targeted_tests`: `photocraft-engine-core` `4,361 passed (5 slow) / 12 skipped` + `photocraft-ui-egui` `210 passed / 6,959 skipped` (`689.1s`)
  - `photocraft_workspace_tests`: `20,289 passed (5 slow) / 0 failed / 102 skipped` (`2,060.27s`)
  - `photocraft_panic_hunt`: `8 passed / 0 failed` (`57.31s`)
  - `photocraft_test_corpus`: `--release --features corpus,heif` passed `1 + 35 + 1,326 + 1 + 229 + 782 + 700` across corpus targets, `0 failed` (`1,218.95s`)
  - `photocraft_build_release`: `photocraft.exe` (`324,107,776 B`, `09559260990958C3`), `photocraft.pdb` (`23,375,872 B`, `141FFAF54F818235`), `photocraft-cli.exe` (`142,048,256 B`, `5A70E05ECBAAB396`), `photocraft_cli.pdb` (`11,464,704 B`, `E6660FE4B2484FCD`) (`1,926.65s`, `4/4` backup match, `photocraft-cli 0.24.1 (dev build, 0c0b0729d)`, smoke test `WINDOW: PhotoCraft`)
  - `photocraft_cleanup` (`product_guard.ps1`): `4/4` equal to backup, `0` leftovers, `photocraft target: 164.3 GB -> 0.77 GB`, `craft-libs target: 27.17 GB -> 0.0 GB`, `D: free: 117.19 GB -> 288.7 GB`

## Pin Alignment

| Dependency | Revision | Source |
|---|---|---|
| `craft-libs` (98 lock entries / 44+2 manifest refs) | `8f00aad601dd848e5883c2f678378e855d749f1a` | `ussoewwin/craft-libs` |
| `egui` (`craft::egui_fork::REV`) | `f587623d46802985d60616a8fe0137913e8f16c9` | `storytold/egui` |
| `winit` | `3fd7ae64762f82a73b78bd24f453f82c4291067d` | `ussoewwin/craft-libs` |
