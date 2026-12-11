# 02 — photocraft: the pin move and the test repair

Photocraft had nothing to merge: its upstream `main` stood at `dd5bf443c1`, which `59139499bf` already contains (behind 0 when the round began). The round's photocraft work is two commits.

## `9ddb4ef2fe` — pin every craft-libs reference at `0b16064e66`

The pin sync is mechanical: `Cargo.toml` and `Cargo.lock` only, never a `.rs` file.

| place | before | after |
|---|---|---|
| `Cargo.toml` craft-libs references | 46 × `7308f0f600` | 46 × `0b16064e66` |
| `Cargo.toml` `[patch.crates-io]` egui | `c4550042e0` | `c81dc5608e` (14 pins) |
| `Cargo.toml` `[patch.crates-io]` winit | `3fd7ae6476` | `e5ef8d206d` (1 pin) |
| `crates/engine-core/Cargo.toml` | 1 × `7308f0f600` (`craft-pcraft-tip`) | 1 × `0b16064e66` |
| `crates/ipp/Cargo.toml` | 1 × `7308f0f600` (`craft-ipp`) | 1 × `0b16064e66` |
| `Cargo.lock` | 106 lines at the old rev | 106 lines at the new rev, 0 at the old (1,012 packages both sides) |

`egui` and winit are read from craft-libs itself: `crates/craft/src/egui_fork.rs`'s `REV` and craft-libs' `Cargo.toml` respectively. The two crate manifests are the ones a conflict round had hand-resolved before; the pin tool does not reach them, so they were updated by hand in the same commit and the lock was then regenerated with `cargo metadata`, which is what makes the pre-launch guard's rev check pass.

### Why the lock could not be regenerated at first

`cargo metadata` fetches git dependencies from the remote by revision. The new merge commit existed only in the local craft-libs clone at that point, so both fetch paths failed:

```
fatal: remote error: upload-pack: not our ref 0b16064e66348dc0ca3300d49e27861e69e86e76
error: failed to load source for dependency `hayro`
```

The fix is the round's own order: the craft-libs suites had already run green on `0b16064e66`, so the branch was pushed to `ussoewwin/craft-libs` first (`7308f0f600..0b16064e66`) and the lock was then regenerated against the pushed revision. No suite ran twice because of this.

## `a62c9a1c9d` — the costly-drag snapshot test allows the snapshot to arrive first

`photocraft_workspace_tests` on the pinned tree failed one test:

```
thread 'canvas::move_ui::tests::a_costly_drag_shows_a_snapshot_and_its_drop_redraws_where_the_layers_land'
panicked at crates/ui-egui/src/canvas/move_ui/tests.rs:782:5:
the canvas is unchanged until the snapshot arrives
```

The assertion at that line was `display_doc(...).is_none()`. The test starts a costly drag (`Down`, `Move`) and assumes the drag's snapshot render — started on its own thread from `Down` — has not finished by the time `Move` returns. On the new pins it sometimes has: the snapshot thread renders the reduced picture, the `Move` frame's canvas pass drains the channel in `snapshot_shapes`, `MovePreview::snapshot.picture` becomes `Some`, and `display_doc` then correctly returns the document with the moving layers hidden. Standalone reproduction: 2 failures in 3 runs; the failures were timing, not a product defect — the shown document is the hidden-layer document the test itself asserts at line 800.

The repair follows the precedent upstream set for the same race in `a_drag_over_the_limit_shows_no_live_copy_and_still_commits` (`2fe0d48f4c`, 2026-12-08): accept the snapshot whenever it arrives, and assert the property that must hold either way.

- If `display_doc` returns `Some`, the shown document must have the moving layer hidden (it must never be a live composite of the drag).
- If it returns `None`, `showing(&app)` must be false (the canvas is unchanged).
- The snapshot buffer is taken from the channel when it is still there, and from `snapshot.picture` when a frame already drained it; the pixel assertions that follow are unchanged.

No assertion was deleted or loosened: the test still proves the drop redraws only where the layers land, the snapshot is reduced and clipped, and the moving band is opaque while the background is not. `cargo test -p photocraft-egui --lib canvas::move_ui` passes 35/35, and the single test passes 5/5 in consecutive runs after the repair; `cargo clippy -p photocraft-ui-egui --all-targets -- -D warnings` exits 0.

## Verification of this round's tree

All six photocraft stages ran at `a62c9a1c9d` and are recorded in `round-ledger.json`:

| stage | result | elapsed |
|---|---|---|
| `photocraft_gates` | exit 0 (fmt, check, clippy, layers, panel-commands, wasm, parity **672/672 live**, lint) | 998.88 s |
| `photocraft_targeted_tests` | **4,670 + 252 passed / 0 failed** | 1,244.64 s |
| `photocraft_workspace_tests` | **22,148 passed (6 slow, 1 flaky) / 102 skipped / 0 failed** | 3,641.91 s |
| `photocraft_panic_hunt` | exit 0 | 167.86 s |
| `photocraft_test_corpus` | exit 0 (`--release --features corpus,heif`) | 1,786.46 s |
| `photocraft_build_release` | exit 0, CLI `photocraft-cli 0.24.6 (dev build, a62c9a1c9)` | 2,387.24 s |

The one flaky test is `photocraft-gpu::it timing::several_command_buffers_sum_their_gpu_time`, which passed on its retry; it measures GPU timestamps and is not part of this round's change.

The release build's own smoke check reported `EXITED: 0` once. The same 15-second check re-run against the same binary reports `WINDOW: *ComfyUI_16432.png — PhotoCraft`, and a manual launch showed the same window; the one-off exit is not reproducible.

Product files (all four updated by the build and matched against the backup):

| file | size | SHA-256 prefix |
|---|---|---|
| `photocraft.exe` | 342,131,712 B | `B8CCC0909AEC2559` |
| `photocraft.pdb` | 24,186,880 B | `E5949082A751B59B` |
| `photocraft-cli.exe` | 146,109,440 B | `C340B5BC2D1B2401` |
| `photocraft_cli.pdb` | 11,669,504 B | `BC67BD8359A6FB42` |
