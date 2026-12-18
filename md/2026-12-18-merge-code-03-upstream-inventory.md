# 03 — Upstream range & verification inventory

- **Upstream ranges merged into photocraft:** `70bc214c87` (`e1b3598b94`), `1eff3e323a` (`4145cc0f1f`), `faff58fc1d` (`b88b7a7ad5`).
- **Upstream range merged into craft-libs:** `e4c775e77d..c761a3a993` (`ae4ec10628`).
- **Frozen upstream tips at release prepare:** photocraft `faff58fc1d` (tested `6eec87cec4`), craft-libs `c761a3a993` (tested `071b52331b`); drift at prepare: photocraft 140, craft-libs 770 (upstream kept moving while the suites ran; the release is cut from the tested tree).
- **Ledger commits:** `6eec87cec4` (photocraft: gates, targeted, workspace, panic_hunt, corpus, build_release) and `071b52331bf9` (craft-libs: design_lint, fork_tests, clippy, workspace_tests).

| suite / gate | commit | result |
|---|---|---|
| `photocraft_gates` | `6eec87cec4` | exit 0 (1813.96s), CI 10 steps passed |
| `photocraft_targeted_tests` | `6eec87cec4` | 6,179 + 3 + 490 passed / 0 failed (2024.25s) |
| `photocraft_workspace_tests` | `6eec87cec4` | 28,808 passed (10 slow, 1 flaky) / 101 skipped / 0 failed (4369.24s) |
| `photocraft_panic_hunt` | `6eec87cec4` | 8 passed / 0 failed (136.10s) |
| `photocraft_test_corpus` | `6eec87cec4` | 795 passed / 11 ignored (1604.93s) |
| `photocraft_build_release` | `6eec87cec4` | exit 0 (3740.29s); `photocraft.exe` 382,438,400 B (`7AD7F48730DDE438`), `photocraft-cli.exe` 162,051,584 B (`19727201D4A0147F`) |
| `craftlibs_design_lint` | `071b52331bf9` | 103 passed (59.34s) |
| `craftlibs_fork_tests` | `071b52331bf9` | 7,257 passed / 3 skipped + `craft-pages --features screen-testing --lib` 172 passed (466.52s) |
| `craftlibs_clippy` | `071b52331bf9` | exit 0 (21.78s) |
| `craftlibs_workspace_tests` | `071b52331bf9` | 31,474 passed (10 slow) / 83 skipped / 0 failed (2154.8s) |

- **Failures met and fixed on the way (all by production code, tests untouched):**
  - `photocraft_targeted_tests` at `d0ef2a66ea`: 3 `notifications_page_tests` failed on a Japanese-locale machine (dialog words Japanese) → fixed in `d19f9fdf80`.
  - `photocraft_workspace_tests` at `5cf250aaea`: 3 failed (2 marquee reply-metadata tests, 1 gradient add-stop test) → fixed in `67db5dc7fa` (app reply shape) and `071b52331b` (craft-libs gradient `parts.rs` port).
  - `photocraft_gates` at `67db5dc7fa`: clippy cognitive complexity 32/30 in `run_command_at_depth` → fixed in `6eec87cec4`.
- **MCP sync:** `photocraft-cli.exe` installed (162,051,584 B, sha256 `19727201d4a0147f`), CLI `0.24.6 (dev build, 6eec87cec)`, `initialize` + `tools/list` OK (20 tools), fork_e2e: `command_list(filter='opacity')`, `layer.new.layer` `position='aboveClipGroup'`, `select.magicWand` `closeGaps=6`, selection observability (`selectionArea=784`, `deltaArea=-3084`), `paint.bucket` `closeGaps=6` — all OK.
