# 2026-12-03 v1.5.5 Merge Documentation Index

This round syncs both `craft-libs` and `photocraft` to upstream `main`, preserves all fork features without regression, repairs post-merge lint and locale test assumptions, verifies all test and release gates, and produces the `craft-libs` `v1.2.2` and `photocraft` `v1.5.5` releases.

## Document Map

| Document | Scope |
|---|---|
| `2026-12-03-v155-merge-code-00-index.md` | Round overview, commit graph, and verification summary |
| `2026-12-03-v155-merge-code-01-craft-libs.md` | `craft-libs` upstream sync (`dbcdfc8354..e579081870`), `trials.rs` lint repair, and 4-suite results |
| `2026-12-03-v155-merge-code-02-photocraft.md` | `photocraft` merge (`03fe6eab0..44f38f0aa`), 3 conflicts, pin bump (`e35a156926`), locale test fix, and 6-stage results |
| `2026-12-03-v155-merge-code-03-upstream-inventory.md` | Complete inventory of upstream commits and dual-modified kept files |
| `2026-12-03-v155-merge-code-04-upstream-code.md` | Detailed code-level resolution notes for conflicts, upstream triggers, and kept fork code |

## Repository States

| Repository | Prior Tag | Merge Commit | Verified Code `HEAD` | Next Tag |
|---|---|---|---|---|
| `craft-libs` | `v1.2.1` | `4787447762a950e1dcb15f50f1a7027449c9da32` | `e35a15692685a07e98fb36c891ca650e19f847a4` | `v1.2.2` |
| `photocraft` | `v1.5.4` | `df069eab65c1a40be3ec88b66c86042bdab6b1ef` | `39d6327746b9ba772cc1adbfa71cbdd45e88aa0a` | `v1.5.5` |

## Verification Totals

- **`craft-libs` (`e35a156926`)**:
  - `craftlibs_design_lint`: `28 passed` (`85.64s`)
  - `craftlibs_fork_tests`: `4635 passed` (14-crate pack) + `129 passed` (`craft-pages --features screen-testing --lib`) (`562.4s`)
  - `craftlibs_clippy`: exit 0 (`73.97s`)
  - `craftlibs_workspace_tests`: `22355 passed (5 slow), 62 skipped` (`1928.12s`)
- **`photocraft` (`39d6327746`)**:
  - `photocraft_gates`: 9/9 steps exit 0 (`573.17s`), menu parity `666 / 666 live (100.0%)`
  - `photocraft_targeted_tests`: `3805 passed (5 slow), 12 skipped` (`photocraft-engine-core`) + `144 passed, 5699 skipped` (`photocraft-ui-egui`) (`477.83s`)
  - `photocraft_workspace_tests`: `18027 passed (5 slow, 2 flaky), 103 skipped` (`2405.85s`)
  - `photocraft_panic_hunt`: `8 passed` (`panic_hunt_shard_0..7`) (`134.31s`)
  - `photocraft_test_corpus`: `3012 passed` across release corpus suites (`2940.38s`)
  - `photocraft_build_release`: `photocraft.exe` (`313,394,176 B`, `D3E99CDECDEC3D51`), `photocraft.pdb` (`22,892,544 B`, `5F3E168D0813D775`), `photocraft-cli.exe` (`140,642,816 B`, `41BC9298E92B7845`), `photocraft_cli.pdb` (`11,399,168 B`, `F8267D2D55B32200`) (`3556.44s`, `4/4` backup match, `photocraft-cli 0.23.1 (dev build, 39d632774)`, 15s GUI smoke test `WINDOW:`)
