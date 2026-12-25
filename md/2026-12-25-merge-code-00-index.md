# 2026-12-25 Merge Round Index (`craft-libs v1.3.9` / `photocraft v1.7.5`)

- `01-craft-libs`: upstream `5f3ebfa92b..22f3fe41fb` (`494` commits, `305` non-merge) merged at `cbf55b9b32`, repaired through `4a1ac23d32`.
- `02-photocraft`: upstream `237c123b85..8514f6e448` (`587` commits, `386` non-merge) merged at `2a9fc533f6`, pinned and repaired through `669271e9cf`.
- `03-upstream-inventory`: summary of dual-modified kept files and fork markers (`27/27`).
- `04-upstream-code`: cross-repo `craft-libs` pins, upstream evolution, and conflict resolutions.

## Verified suites (all exit 0)

| Repository | Stage | Commit | Result |
|---|---|---|---|
| `craft-libs` | `craftlibs_design_lint` | `4a1ac23d32` | `115 passed (1 slow), 0 skipped` (`86.18s`) |
| `craft-libs` | `craftlibs_fork_tests` | `4a1ac23d32` | `8,611 passed, 4 skipped` + `craft-pages` `179 passed` (`1,025.78s`) |
| `craft-libs` | `craftlibs_clippy` | `4a1ac23d32` | exit 0 (`55.75s`) |
| `craft-libs` | `craftlibs_workspace_tests` | `4a1ac23d32` | `34,919 passed (9 slow), 85 skipped` (`3,826.40s`) |
| `photocraft` | `photocraft_gates` | `669271e9cf` | exit 0, 9 steps (`422.92s`) |
| `photocraft` | `photocraft_targeted_tests` | `669271e9cf` | `6,959 + 3 + 679 passed, 0 failed` (`490.23s`) |
| `photocraft` | `photocraft_workspace_tests` | `669271e9cf` | `32,238 passed (1 slow, 1 flaky), 102 skipped` (`3,933.03s`) |
| `photocraft` | `photocraft_panic_hunt` | `669271e9cf` | `8 passed, 0 failed` (`216.36s`) |
| `photocraft` | `photocraft_test_corpus` | `669271e9cf` | `3,838 passed, 31 ignored` (`1,042.36s`) |
| `photocraft` | `photocraft_build_release` | `669271e9cf` | exit 0 (`2,470.63s`), 4/4 products verified |

## Release products (`669271e9cf`)

- `photocraft.exe`: `419,122,688` B, SHA-256 `F52C3DFD4254ACED`
- `photocraft.pdb`: `27,938,816` B, SHA-256 `FFD0211AEF7BC6B3`
- `photocraft-cli.exe`: `169,526,272` B, SHA-256 `0BAF9CA773798395` (`photocraft-cli 0.24.6 (dev build, 669271e9c)`)
- `photocraft_cli.pdb`: `13,381,632` B, SHA-256 `13AB6217A0BC3432`
