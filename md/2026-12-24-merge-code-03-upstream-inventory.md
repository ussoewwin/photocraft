# 2026-12-24 — Upstream Range & Verification Inventory (`v1.7.3` / craft-libs `v1.3.8`)

## Upstream Commit Ranges

- **PhotoCraft:** `5f819d12fd..8035f0c492` (`640` commits, `444` non-merge; merge `579a14f1c7`, `476 files changed, 28337 insertions(+), 2612 deletions(-)`).
- **craft-libs:** `55a005a043..c3fb99ac7c` (`911` commits, `686` non-merge; merge `f8d37e8ebe`, `962 files changed, 76749 insertions(+), 7309 deletions(-)`).
- **Frozen upstream tips:** photocraft `8035f0c492` (tested `24eb6281be`), craft-libs `c3fb99ac7c` (tested `620122c825`).
- **Pinned `egui` / `winit`:** `3825167ffcd80f99c1c72993f084d7cd86c50ba9` / `60d49bec0ab21a0f085dd0f89587771d42fdeda4`.
- **Menu parity:** `711 of 715 menu items live (99.4%).`

## Verified Test & Build Matrix

### `craft-libs` (`620122c825`, job `20261223-203806-craftlibs_all-79557a`)

| Suite | Result | Duration |
|---|---|---|
| `craftlibs_design_lint` | `115 passed (1 slow), 0 skipped` | `134.70s` |
| `craftlibs_fork_tests` | `8,388 passed, 3 skipped` + `craft-pages`: `179 passed, 0 failed` | `1,854.05s` |
| `craftlibs_clippy` | exit 0 | `401.98s` |
| `craftlibs_workspace_tests` | `34,384 passed (16 slow), 84 skipped` | `6,219.74s` |

### `photocraft` (`24eb6281be`, job `20261224-063535-photocraft_all-a38ca5`)

| Stage | Result | Duration |
|---|---|---|
| `photocraft_gates` | exit 0 (9 steps) | `466.26s` |
| `photocraft_targeted_tests` | `6,815 (1 slow, 12 skipped) + 3 (3,534 skipped) + 635 (12,845 skipped) passed / 0 failed` | `630.69s` |
| `photocraft_workspace_tests` | `31,741 passed (1 flaky), 102 skipped, 0 failed` | `2,812.80s` |
| `photocraft_panic_hunt` | `8 passed, 0 failed` | `115.01s` |
| `photocraft_test_corpus` | `3,788 passed, 31 ignored, 0 failed` | `1,751.50s` |
| `photocraft_build_release` | exit 0, CLI `photocraft-cli 0.24.6 (dev build, 24eb6281b)`, smoke EXITED: 0 | `2,529.18s` |

### Release Products & MCP Sync

| Artifact | Size (bytes) | SHA-256 (prefix 16) |
|---|---|---|
| `photocraft.exe` | `414,713,344` | `0D81D41E849A9C1C` |
| `photocraft.pdb` | `27,684,864` | `D854C1250FFB5FA1` |
| `photocraft-cli.exe` | `167,890,432` | `876303BD0A451F6C` |
| `photocraft_cli.pdb` | `13,258,752` | `FFEDE7D24640281D` |

- `photocraft_cleanup`: `photocraft target: 183.04 GB -> 1.11 GB`, `craft-libs target: 0.0 GB -> 0.0 GB`, `D: free: 150.06 GB -> 310.53 GB`, `4/4 equal to backup: True`, `0 leftovers`.
- `photocraft_sync_mcp`: installed `C:\Users\ussoe\.cargo\bin\photocraft-cli.exe`, `tools/list OK (20 tools)`, 5/5 `fork_e2e` checks OK.
