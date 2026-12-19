# 03 — Upstream range & verification inventory

- **Upstream range merged into photocraft:** `faff58fc1d..3257bf2425` (`fc115fd3f8`, `778 files changed, 44237 insertions(+), 8743 deletions(-)`); the range carries 1,325 upstream commits (794 non-merge; `git diff --shortstat faff58fc1d 3257bf2425` = 778 files, 40192 insertions(+), 4603 deletions(-)).
- **Upstream range merged into craft-libs:** `0cc3e870ad..5e48e120e9` (`06181ffab4`); 1,197 upstream commits (887 non-merge; `1561 files changed, 112164 insertions(+), 21294 deletions(-)`).
- **Frozen upstream tips at release prepare:** photocraft `3257bf2425` (tested `1424b66bec`), craft-libs `5e48e120e9` (tested `fd5a6023af`); drift at prepare: photocraft 435, craft-libs 193 (upstream kept moving while the suites ran; the release is cut from the tested tree).
- **Ledger commits:** `1424b66bec` (photocraft: gates, targeted, workspace, panic_hunt, corpus, build_release) and `fd5a6023af` (craft-libs: design_lint, fork_tests, clippy, workspace_tests).

| suite / gate | commit | result |
|---|---|---|
| `photocraft_gates` | `1424b66bec` | exit 0 (745.51s), 9 steps passed |
| `photocraft_targeted_tests` | `1424b66bec` | 6,335 + 3 + 535 passed / 0 failed (1001.51s) |
| `photocraft_workspace_tests` | `1424b66bec` | 29,612 passed (11 slow, 1 flaky) / 102 skipped / 0 failed (5475.92s) |
| `photocraft_panic_hunt` | `1424b66bec` | 8 passed / 0 failed (229.26s) |
| `photocraft_test_corpus` | `1424b66bec` | 3,686 passed / 31 ignored (2509.71s) |
| `photocraft_build_release` | `1424b66bec` | exit 0 (3891.76s); `photocraft.exe` 390,793,216 B (`6E04A3E5AA69E7B1`), `photocraft.pdb` 26,218,496 B (`6CEDD6C9A1868600`), `photocraft-cli.exe` 163,530,240 B (`00EDCF11F383D829`), `photocraft_cli.pdb` 13,111,296 B (`0B16EBFA9D9D8CB6`); CLI `photocraft-cli 0.24.6 (dev build, 1424b66be)`; smoke `WINDOW: PhotoCraft` |
| `craftlibs_design_lint` | `fd5a6023af` | 103 passed (1 slow) (68.51s) |
| `craftlibs_fork_tests` | `fd5a6023af` | 7,640 passed / 3 skipped + `craft-pages --features screen-testing --lib` 173 passed (520.92s) |
| `craftlibs_clippy` | `fd5a6023af` | exit 0 (9.71s) |
| `craftlibs_workspace_tests` | `fd5a6023af` | 32,597 passed (11 slow) / 83 skipped / 0 failed (2360.24s) |

- **Failures met and fixed on the way:**
  - `craftlibs_clippy` (before `2967e6ec5d`): cognitive-complexity 31/30 in `keys/input.rs` and the `needless_borrows_for_generic_args` in `linked.rs` → fixed in `2967e6ec5d` and `46820a1b6c`.
  - `craftlibs_workspace_tests` at `2967e6ec5d` (job `20261219-092236-craftlibs_all-2393d6`): 4 failed (`craft-platform clipboard_tests::a_gnome_list_reads_as_files_and_a_long_list_is_too_large`, `craft-settings integration::items::settings_in_browser_items_survive_a_reload_and_an_oversized_save`, `craft-theme integration::dumps::color_token_table_dump`, `craft-theme-automation::mcp files_stay_inside_the_roots_and_the_library_needs_its_grant`) → fixed in `b9185b57ab` and `fd5a6023af`.
  - `photocraft_gates` at `fdb08e94cb` (job `20261219-120047-photocraft_all-bcbdcc`): `cargo check --workspace --all-targets` failed with 22 errors against the merged craft-libs theme APIs (`ThemeChoice::System`, `favorite_items`, scoped `SuiteClient`, removed `AppearancePage`) → fixed in `17762a4833`.
  - `photocraft_gates` at `17762a4833` (job `20261219-131551-photocraft_all-1c1f20`): `cargo xtask ci lint` failed `scorecard: docs/scorecard.md is stale` → fixed in `0dad2e5d5d` (parity-checklist regenerated in the same pass).
  - `photocraft_targeted_tests` at `0dad2e5d5d` (job `20261219-135619-photocraft_all-b67fff`): 3 `prefs_ui` tests failed → fixed in `0a120773b2`.
  - `photocraft_targeted_tests` at `0a120773b2` (job `20261219-145157-photocraft_all-7aae12`): `theme_star_saves_favorite_and_menu_groups_it` failed (`Classic` is not a visible row in the virtualized `AppearanceGroup` list) → fixed in `bcc879b2e4`.
  - `photocraft_workspace_tests` at `bcc879b2e4` (job `20261219-151657-photocraft_all-0a4c48`): 2 `menus` tests failed (the new `ThemeMenu` nests the theme rows in the Light Theme / Dark Theme submenus and keeps `mode`, not `current`) → fixed in `1424b66bec`.
  - `photocraft_workspace_tests` at `1424b66bec` (job `20261219-173738-photocraft_all-aaa74d`): 29,612 passed with 1 flaky (`photocraft-gpu::it timing::several_command_buffers_sum_their_gpu_time`, first try failed, TRY 2 passed), 0 failed.
- **Notes on this round:** the fork's inline test module in craft-libs `crates/font-manager/src/picker/rank.rs` (`a_kana_sample_needs_every_canonical_vowel`, `classifies_japanese_and_cjk_families`) was replaced by upstream's file in the merge and is not re-added; `tests/it/picker.rs` `classifies_japanese_and_cjk_families` stays. Restoring the inline module is recorded as a follow-up.
- **MCP sync:** `photocraft-cli.exe` installed (163,530,240 B, sha256 `00edcf11f383d829`), CLI `0.24.6 (dev build, 1424b66be)`, `initialize` + `tools/list` OK (20 tools), fork_e2e: `command_list(filter='opacity')`, `layer.new.layer` `position='aboveClipGroup'`, `select.magicWand` `closeGaps=6`, selection observability (`selectionArea=784`, `deltaArea=-3084`), `paint.bucket` `closeGaps=6` — all OK.
