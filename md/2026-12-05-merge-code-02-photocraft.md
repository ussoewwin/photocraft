# 2026-12-05 v1.5.6 `photocraft` Merge

Upstream `photocraft` `main` advanced from `0700755608` to `f70dc2b6f6` while the fork was
being verified, so the merge was redone against the new tip.

## Merge

| Item | Value |
|---|---|
| Fork base | `48be1a73a0` |
| Upstream tip | `f70dc2b6f6` |
| Upstream commits merged | 133 |
| Merge result | `c2edfabefbdd` |
| Shortstat | 110 files changed, 4028 insertions(+), 436 deletions(-) |
| Conflicts | 5 (`Cargo.lock`, `Cargo.toml`, `crates/ui-egui/src/dialogs/image_processor_ui/settings.rs`, `docs/parity-checklist.md`, `docs/scorecard.md`) |
| Files kept from the fork | 14 (differing from both parents) |
| Behind upstream after the merge | 0 |

## Conflict resolutions

| File | Resolution |
|---|---|
| `Cargo.toml` | upstream's manifest, then all 44 `craft-libs` references repointed to `ussoewwin/craft-libs` `bd781e62f8`; `egui` stays at `399fc6e0ea65059e37de680f11ebbd177bf7d4ff` (= `craft::egui_fork::REV`), `winit` at `3fd7ae64762f82a73b78bd24f453f82c4291067d` |
| `Cargo.lock` | regenerated from the realigned manifest (`99 ussoewwin/craft-libs` entries at `bd781e62f8`) |
| `crates/ui-egui/src/dialogs/image_processor_ui/settings.rs` | upstream's version verbatim: the newer `craft_xml` refuses a bare `&` before it yields a span, so upstream reads leniently first (`settings.rs:165`) and still reports `unescaped ampersand` |
| `docs/parity-checklist.md` | upstream's regenerated table (`671 of 671 menu items live (100.0%)`, line 5) |
| `docs/scorecard.md` | upstream's regenerated table (`671 of 671 menu items live (100.0%)`, line 14) |

## Post-merge repair

`5a9eb99bb5` restores `crates/io/tests/it/psd_import_file.rs` to upstream's content. The fork had
added a serialising mutex around the three `*_with_engine_held` cases; that was the wrong remedy.
The real cause was `cargo test`'s default thread count (one per CPU): with the default parallelism
the ten-second receive bound in `psd_import_file.rs:296` expired, and the file failed with
`no-type native PSD waited for the held text engine`. The pipeline now pins
`RUST_TEST_THREADS=4` for every stage, the same parallelism the workspace suites already use, and
the upstream test file passes unchanged (`700 passed / 0 failed`).

## Stage Results

| Stage | Result | Time |
|---|---|---|
| `photocraft_gates` | 9/9 steps exit 0 | `98.33s` |
| `photocraft_targeted_tests` | `4250 passed` + `179 passed`, 0 failed | `423.19s` |
| `photocraft_workspace_tests` | `19677 passed (5 slow, 1 flaky)`, 102 skipped, 0 failed | `1581.25s` |
| `photocraft_panic_hunt` | exit 0 | `20.32s` |
| `photocraft_test_corpus` | `700 passed` (`photocraft-io`), 0 failed | `81.79s` |
| `photocraft_build_release` | 4/4 products built and backed up, smoke `EXITED: 0` | `1600.69s` |
| Job total | exit 0 | `3807.06s` |

The one flaky trial is `photocraft-gpu::it timing::gpu_time_tracks_execution_not_submission`: it
failed on the first attempt (`gpu time 0.8 ms looks like the submit time 0.8 ms, not the execution`)
and passed on the retry, so the suite reports `1 flaky` and `0 failed`.

## Products

| File | Size | SHA-256 |
|---|---|---|
| `photocraft.exe` | 320,222,208 B | `4C19316D41B427BC` |
| `photocraft.pdb` | 23,220,224 B | `BCC4B6D881F80B27` |
| `photocraft-cli.exe` | 141,607,936 B | `237F608DC054E99D` |
| `photocraft_cli.pdb` | 11,456,512 B | `041DCA566707E4F2` |

`photocraft-cli --version` reports `photocraft-cli 0.23.1 (dev build, 5a9eb99bb)`.
