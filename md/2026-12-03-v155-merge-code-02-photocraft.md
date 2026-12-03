# 2026-12-03 v1.5.5 Round: `photocraft` Merge & Verification

## Upstream Range & Merge

- **Upstream range:** `03fe6eab0..44f38f0aa` (`315` commits total, `198` non-merge commits)
- **Merge commit:** `df069eab65c1a40be3ec88b66c86042bdab6b1ef`
- **Merge diffstat (`df069eab65^1..df069eab65`):** `300 files changed, 15069 insertions(+), 765 deletions(-)`
- **Conflict files (`--remerge-diff`):** `3`
  - `crates/ui-egui/src/canvas/tools/move_tool.rs`
  - `docs/parity-checklist.md`
  - `docs/scorecard.md`
- **Dual-modified kept files:** `30` files preserving fork behavior alongside upstream updates.

## Post-Merge Repair Commits

1. **`1f440e36b2` — `chore(deps): bump craft-libs pin to e35a156926`**
   - Updated all 42 `ussoewwin/craft-libs` references in `Cargo.toml` and `Cargo.lock` from `466d69537f3bdbeee325369e44df3d5c3b034bb6` to `e35a15692685a07e98fb36c891ca650e19f847a4` (`egui_fork::REV = 861d60a65c50850e995bbb3dcee7c1f3b06815f6`).
   - Diffstat: `2 files changed, 139 insertions(+), 139 deletions(-)`.
2. **`39d6327746` — `Keep reset warning dialogs test in English on non-English locales`**
   - Upstream PR #18919 (`148ab641a` / `de1112fb5`) added `crates/ui-egui/src/prefs/reset_warning_dialogs_tests.rs`, which queries AccessKit for the English checkbox label `"Automatically Check for Updates"`. On Japanese Windows hosts under the default `auto` locale, the preference rendered as `"アップデートを自動的に確認"`.
   - Fixed `harness` in `crates/ui-egui/src/prefs/reset_warning_dialogs_tests.rs` by setting `let _ = app.run("prefs.set", json!({"values": {"interface.language": "en"}}));` after app initialization (matching `prefs_ui/tests.rs:174`), and verified `rustfmt --edition 2024 --check` and targeted tests (`144 passed`).

## Verification Results on `39d6327746`

| Stage | Command Scope | Result | Elapsed |
|---|---|---|---|
| `photocraft_gates` | fmt, clippy, xtask ci/check, parity (666/666 live), scorecard | exit 0 (9/9 steps) | 573.17s |
| `photocraft_targeted_tests` | `photocraft-engine-core` + `photocraft-ui-egui` reset/prefs pack | 3805 + 144 passed | 477.83s |
| `photocraft_workspace_tests` | `cargo nextest run --workspace --no-fail-fast --test-threads 4` | 18027 passed (5 slow, 2 flaky), 103 skipped | 2405.85s |
| `photocraft_panic_hunt` | `photocraft-engine --test panic_hunt -- --ignored` | 8 passed (`shard_0..7`, 33.55s) | 134.31s |
| `photocraft_test_corpus` | `cargo xtask test-corpus` (`--release --features corpus,heif`) | 3012 passed across 7 test invocations | 2940.38s |
| `photocraft_build_release` | `cargo xtask craftlibs off` + clean check + `cargo build --release -p photocraft -p photocraft-cli` | 4/4 backup match, CLI `--version`, 15s GUI `WINDOW:` | 3556.44s |

### Flaky Retries Noted in `photocraft_workspace_tests` (`b9fc9b`)

Both retried and passed `2/2` cleanly in the workspace run:
- `photocraft-gpu::it timing::gpu_time_tracks_execution_not_submission` (`TRY 1 FAIL` 4.563s, `TRY 2 PASS` 4.363s)
- `photocraft-ui-egui canvas::background_redraw::gpu_tests::showing_a_hidden_layer_again_reuses_the_redraw_from_before_it_was_hidden` (`TRY 1 ABORT` 6.740s, `TRY 2 PASS` 6.631s)
