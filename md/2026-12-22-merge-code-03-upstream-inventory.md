# 2026-12-22 — Upstream Range & Verification Inventory (`v1.7.2` / craft-libs `v1.3.7`)

## Upstream Range

- **`photocraft`:** `e3f439eeda..8884ac8b5b` (`1,055` commits, `644` non-merge; `648 files changed, +31,259 / -11,022` at merge `0134e4b25d`).
- **`craft-libs`:** `51f9512fe1..fc55f798b2` (`418` commits, `297` non-merge; `367 files changed, +27,661 / -1,595` at merge `08ccd985da`).
- **Pins:** `craft-libs` `2488e26438c9433940fc52546c9b0c4827d2ec7f`, `egui` `600b52a40c0198f45567e3768eb359182aae7675`, `winit` `60d49bec0ab21a0f085dd0f89587771d42fdeda4`, `craft-i18n` `e56d26244b`.

## Verification Results

### `craft-libs` (`2488e26438`, job `20261222-053023-craftlibs_all-813e19`)

| Stage | Result |
|---|---|
| `craftlibs_design_lint` | exit 0 (`114 passed, 0 skipped`, `61.08s`) |
| `craftlibs_fork_tests` | exit 0 (`7,936 passed, 3 skipped` + `craft-pages` `178 passed, 0 failed`, `910.77s`) |
| `craftlibs_clippy` | exit 0 (`168.59s`) |
| `craftlibs_workspace_tests` | exit 0 (`33,373 passed (11 slow), 84 skipped`, `3013.12s`) |

### `photocraft` (`0655a83089`, job `20261222-064147-photocraft_all-c65edd`)

| Stage | Result |
|---|---|
| `photocraft_gates` | exit 0 (`2279.66s`, 9 steps: status, fmt, check, clippy, layers, panel-commands, wasm, parity, ci lint) |
| `photocraft_targeted_tests` | exit 0 (`6,656` (12 skipped) + `3` (3,445 skipped) + `595` (12,376 skipped) passed, `2455.37s`) |
| `photocraft_workspace_tests` | exit 0 (`30,783 passed (1 slow, 1 flaky)`, `102 skipped`, `5713.92s`) |
| `photocraft_panic_hunt` | exit 0 (`8 passed, 0 failed, 2 filtered out`, `350.73s`) |
| `photocraft_test_corpus` | exit 0 (`1 + 39 + 1,610 (9 ignored) + 2 (8 ignored) + 323 + 916 (2 ignored) + 821 (12 ignored) = 3,712 passed, 31 ignored`, `2103.81s`) |
| `photocraft_build_release` | exit 0 (`2497.44s`): `photocraft.exe` 407,055,872 B (`DAB77619BCBE6206`), `photocraft.pdb` 27,086,848 B (`8C7217541B5EB735`), `photocraft-cli.exe` 165,499,392 B (`73068561934B6FC4`), `photocraft_cli.pdb` 13,185,024 B (`97D63D91FAC926C1`), CLI `photocraft-cli 0.24.6 (dev build, 0655a8308)`, smoke EXITED: 0 |
| `photocraft_cleanup` & `photocraft_sync_mcp` | 4/4 products match backup, `D:` free `327.11 GB`, `photocraft-cli.exe` deployed (`73068561934b6fc4`), `initialize + tools/list OK (20 tools)` + 5/5 `fork_e2e` PASS |
