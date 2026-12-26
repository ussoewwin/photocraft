# 2026-12-26 Merge Round Index (`craft-libs v1.4.0` / `photocraft v1.7.6`)

- `01-craft-libs`: upstream `22f3fe41fb..b4436502e0` (`1,226` commits, `769` non-merge) merged at `416eaa1bcd`, repaired through `d9ca93445f`, released as `v1.4.0` (`cb4caf5c82`).
- `02-photocraft`: upstream `8514f6e448..3f0f2be1e4` (`3,680` commits, `2,441` non-merge) merged at `af2e68bfda`, pinned and repaired through `f66bbdc85a`, changelog committed at `5c7916b1b9`.
- `03-upstream-inventory`: summary of dual-modified kept files (`34` in `craft-libs`, `84` in `photocraft`) and fork markers (`27/27`).
- `04-upstream-code`: cross-repo `craft-libs` pins, upstream evolution, and conflict resolutions.

## Verified suites (all exit 0)

| Repository | Stage | Commit | Result |
|---|---|---|---|
| `craft-libs` | `craftlibs_design_lint` | `d9ca93445f` | `157 passed, 0 failed` (`59.09s`) |
| `craft-libs` | `craftlibs_fork_tests` | `d9ca93445f` | `9,131 passed, 4 skipped` + `craft-pages` `179 passed` (`409.33s`) |
| `craft-libs` | `craftlibs_clippy` | `d9ca93445f` | exit 0 (`12.92s`) |
| `craft-libs` | `craftlibs_workspace_tests` | `d9ca93445f` | `36,555 passed (8 slow), 85 skipped` (`2,330.37s`) |
| `photocraft` | `photocraft_gates` | `f66bbdc85a` | exit 0, 9 steps (`168.61s`) |
| `photocraft` | `photocraft_targeted_tests` | `f66bbdc85a` | `7,699 + 3 + 788 passed, 0 failed` (`470.96s`) |
| `photocraft` | `photocraft_workspace_tests` | `f66bbdc85a` | `35,571 passed (1 slow, 2 flaky), 102 skipped` (`3,722.70s`) |
| `photocraft` | `photocraft_panic_hunt` | `f66bbdc85a` | `8 passed, 0 failed` (`195.11s`) |
| `photocraft` | `photocraft_test_corpus` | `f66bbdc85a` | `4,076 passed, 31 ignored` (`2,123.63s`) |
| `photocraft` | `photocraft_build_release` | `f66bbdc85a` | exit 0 (`29.94s` incremental / `3,097.93s` clean), 4/4 products verified |

## Release products (`f66bbdc85a`)

- `photocraft.exe`: `436,152,832` B, SHA-256 `7208E2E5CE554A67E50D01DAF289DA23CA67EA5694DC15A3DDABF739F5FC6AB3`
- `photocraft.pdb`: `28,831,744` B, SHA-256 `84ACB62C1580515A5C271AFC7FB1E194659050B0F7BD68644787FCD7D5B30BE3`
- `photocraft-cli.exe`: `173,972,992` B, SHA-256 `31E6D32DB1A553D248495296399B051E1BFC9F97D4403CA443A9F71F75E7D63F` (`photocraft-cli 0.24.6 (dev build, f66bbdc85)`)
- `photocraft_cli.pdb`: `13,627,392` B, SHA-256 `B747D3B73B66265AC835DE045186527A75CD0C0AC21B24C44A8297D7187BCC1E`
- `photocraft_sync_mcp`: `tools=20`, `fork_e2e` `5/5 OK`
