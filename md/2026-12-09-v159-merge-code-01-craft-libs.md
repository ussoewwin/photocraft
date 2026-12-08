# `craft-libs` Upstream Sync (`d22f2af094..4583f8d7b6`, Release `v1.2.5`)

## Merge Summary

- Merge commit: `28c66e8463258eb9a77d1e8e4c7c9aa94790b15d` (parents `d22f2af09416fbb5d054915775e16f303287edb3` fork, `4583f8d7b69737f20e9a24c0897504fceb23896d` `upstream/main`)
- Upstream volume: `2,475` commits (`1,585` non-merge); parent diff `1,633 files changed, 134,034 insertions(+), 13,320 deletions(-)`
- `upstream/main` behind count at merge (`28c66e846325`): `0`
- Conflict files (`3`): `crates/atomic/src/tests.rs`, `crates/captions/src/ass.rs`, `crates/ui-contract/src/runtime/keys/input.rs`
- Dual-modified kept files (`31`): `.github/workflows/workspace.yml`, `CHANGELOG.md`, `Cargo.lock`, `crates/automation/tests/it/control.rs`, `crates/automation/tests/it/synthetic.rs`, `crates/color-ui/src/ui/gradient/editor/bar.rs`, `crates/color-ui/src/ui/picker/channel.rs`, `crates/font-manager/src/picker.rs`, `crates/font-manager/src/picker/rank.rs`, `crates/font-manager/src/picker/rows.rs`, `crates/font-manager/tests/it/picker.rs`, `crates/mesh/src/obj.rs`, `crates/print/src/lib.rs`, `crates/print/src/spool.rs`, `crates/print/src/windows.rs`, `crates/ui-contract/src/primitives/mod.rs`, `crates/ui-contract/src/runtime/egui/injected.rs`, `crates/ui-contract/src/runtime/egui/text_edit.rs`, `crates/ui-contract/src/runtime/focus/policy.rs`, `crates/ui-contract/src/runtime/keys.rs`, `crates/ui-contract/src/runtime/keys/input.rs`, `crates/ui-contract/src/runtime/keys/route.rs`, `crates/ui-contract/src/runtime/layout_memory.rs`, `crates/ui-contract/src/runtime/windows.rs`, `crates/ui-contract/src/testing/key_trials.rs`, `crates/ui-contract/tests/it/runtime/mod.rs`, `crates/ui-contract/tests/it/runtime/windows.rs`, `crates/ui-panels/src/rails/flyout.rs`, `crates/ui-widgets/src/buttons/icon_button.rs`, `crates/ui-widgets/src/pickers/select.rs`, `crates/ui-widgets/src/text/word_run.rs`

## Conflict Resolution & Post-Merge Repairs (`ae4b72bd6f`, `b850473458`)

1. **`crates/atomic/src/tests.rs` (`28c66e8463`)**:
   - Upstream added `Hooked` fault-injection fields and converged on `std::fs::metadata(&p).ok().map(|m| m.len())` in `the_recovery_folder_is_flushed_before_the_file_is_written` (`crates/atomic/src/tests.rs:1244-1263`). Took upstream whole (`^2 == merge`).
2. **`crates/captions/src/ass.rs` (`28c66e8463`)**:
   - Upstream used `'\\' => out.push_str("\\{\\}")` (`crates/captions/src/ass.rs:219`). Took upstream whole (`^2 == merge`), verified green in workspace `craft-captions` tests.
3. **`crates/ui-contract/src/runtime/keys/input.rs` (`28c66e8463`)**:
   - Retained fork Space activation (`KeyEvent::Release` sets `batch.space_release_pending = true` when `!self.canvas_space`, `space_releases` sweep on arriving events, `ends_pass` non-deferral for bare Space press/release) alongside upstream `primary_drag_escape` handling (`input.rs:159, 807, 815-816, 851, 886`).
4. **`ae4b72bd6f` — `ui-widgets: keep space activation on WordRun KEYS alongside moves`**:
   - Merged duplicate `const KEYS` definitions in `crates/ui-widgets/src/text/word_run.rs:296` into `const KEYS: KeyUse = KeyUse::of(Self::INPUT).with_moves().with_space_activation();`.
5. **`b850473458` — `ui-patterns: drop needless borrow in named preset menu key`**:
   - Changed `file_part(command).and_then(&key)` to `file_part(command).and_then(key)` at `crates/ui-patterns/src/patterns/presets/named.rs:434` to clear `clippy::needless_borrows_for_generic_args`.

## Verification Results (`b850473458`)

| Suite | Result | Duration |
|---|---|---|
| `craftlibs_design_lint` | 29 passed / 0 skipped | 58.42s |
| `craftlibs_fork_tests` | 5,935 passed, 2 skipped + 148 `craft-pages --features screen-testing --lib` passed | 485.3s |
| `craftlibs_clippy` | exit 0 (`--workspace --all-targets -- -D warnings`) | 10.71s |
| `craftlibs_workspace_tests` | 27,617 passed (9 slow), 0 failed, 78 skipped | 2,576.73s |

Published `ussoewwin/craft-libs` `v1.2.5` (annotated tag `5b0816ffe2` on `cf4fca5ab9`, read-back equal `53816` chars).
