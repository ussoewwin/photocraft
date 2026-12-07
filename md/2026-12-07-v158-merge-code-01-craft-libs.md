# `craft-libs` Upstream Sync (`e17f3cd10c..55ce4428be`, Release `v1.2.4`)

## Merge Summary

- Merge commit: `8ef65112247f` (parents `e17f3cd10c` fork, `55ce4428be` `upstream/main`)
- Upstream volume: `500` commits (`292` non-merge); parent diff `355 files changed, 41,823 insertions(+), 6,126 deletions(-)` (merge diff `288 files changed, 41,551 insertions(+), 1,982 deletions(-)`)
- `upstream/main` behind count at verified `HEAD` (`086f04bd7f`): `0`
- Conflict files (`1`): `crates/audio/src/track.rs`
- Dual-modified kept files (`9`): `CHANGELOG.md`, `Cargo.lock`, `crates/audio/src/track.rs`, `crates/ui-contract/src/primitives/mod.rs`, `crates/ui-contract/src/runtime/egui/text_edit.rs`, `crates/ui-contract/src/runtime/layout_memory.rs`, `crates/ui-contract/src/runtime/windows.rs`, `crates/ui-contract/tests/it/runtime/windows.rs`, `crates/ui-panels/src/rails/flyout.rs`

## Conflict Resolution & Post-Merge Repair (`086f04bd7f`)

1. **`crates/audio/src/track.rs` (`8ef6511224`)**:
   - Upstream added native Vorbis packet decoding (`vorbis_needs_its_feature_and_its_header_packets` at `crates/audio/src/track.rs:1416`) while HEAD held `e_ac3_packets_of_different_lengths_or_short_syncframes_are_not_indexed`, `alac_needs_a_sample_rate`, `alac_needs_its_cookie`, and `codecs_without_a_packet_decoder_are_unsupported`.
   - Retained all fork E-AC-3 and ALAC tests alongside `vorbis_needs_its_feature_and_its_header_packets`, and updated `codecs_without_a_packet_decoder_are_unsupported` to assert `CodecId::H264` instead of `CodecId::Vorbis`.
2. **`086f04bd7f` — `fix(atomic): inspect locked destination length via metadata on Windows`**:
   - Upstream's `the_recovery_folder_is_flushed_before_the_file_is_written` (`crates/atomic/src/tests.rs:1231`) called `std::fs::read(&p).ok()` inside the `fs.flushing` hook while `sync_recovery_folder` (`crates/atomic/src/lib.rs:945`) held a Windows mandatory exclusive `LockFileEx` via `lock_for_copy(&to)` (`lib.rs:975`).
   - Replaced `std::fs::read(&p).ok()` (`Some(Some(Vec::new()))`) with `std::fs::metadata(&p).ok().map(|m| m.len())` (`Some(Some(0))`) so checking that the newly created destination file is still empty does not fail with a second-handle lock violation on Windows.

## Cross-Repo Highlights Relevant to PhotoCraft

- `32fb22de8c` (`print: winprint 148d4a68: programs start without windows.data.pdf.dll`): switches `windows.data.pdf.dll` (`PdfCreateRenderer`) lookup to runtime `LoadLibrary`/`GetProcAddress`, removing the DLL from static/delay-load import tables (`photocraft` `apps/photocraft/tests/windows_delay_loads.rs` updated to assert non-load-time import while keeping `/DELAYLOAD:prntvpt.dll`).
- `ce3c4442fe` / `6958df15a4` (`layers: LayersPanel::filter_enabled`): draws a read-only greyed filter bar directly inside `LayersPanel`, enabling `photocraft` `#21144` (`panels/layers.rs`) and letting `photocraft` retire its temporary `#17660` outer `LayerFilterBar` workaround.

## Verification Results (`086f04bd7f`)

| Suite | Result | Duration |
|---|---|---|
| `craftlibs_design_lint` | 29 passed / 0 skipped | 58.41s |
| `craftlibs_fork_tests` | 5,357 passed + 135 `craft-pages --features screen-testing --lib` passed | 326.48s |
| `craftlibs_clippy` | exit 0 (`--workspace --all-targets -- -D warnings`) | 10.07s |
| `craftlibs_workspace_tests` | 25,535 passed (10 slow), 0 failed, 67 skipped | 1,736.64s |
