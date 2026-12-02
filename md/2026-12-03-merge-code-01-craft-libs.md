# craft-libs, the fork's code

Range merged: `be415e6985..77ade517ec` (444 commits, 283 non-merge) into the fork's `main` at `be415e6985`. Merge commit `7befdcb26f` touches 319 files (`+26,321 / -1,532` lines) at `behind upstream/main = 0`, followed by repair commit `466d69537f`.

## The conflict

One file conflicted. Both sides were kept (`dropped_upstream=0`, `lost_fork=0`).

| file | the two sides | the answer |
|---|---|---|
| `crates/ui-contract/src/runtime/keys/input.rs` | upstream added `viewport` parameter to `ends_pass` and `(batch, visible, later, split)` return tuple; fork held `space_releases` pre-scan and `batch.space_release_pending` Space activation release tracking | kept upstream's `ends_pass(ctx, viewport, batch, event)` and `split.get_or_insert(batch.place)` alongside the fork's `KeyEvent::Release` `space_release_pending`, `space_releases` scan, and defer comment |

## The repair commit (`466d69537f`)

| file | what it repaired | why |
|---|---|---|
| `crates/design-lint/src/workspace.rs` | added `"UnderlineFrame"` to `CLOSED` | upstream PR #4678 added public struct `UnderlineFrame` (`crates/ui-widgets/src/tabs/underline.rs:7`) built via struct expressions in tests, triggering `api/non-exhaustive` |
| `crates/color-ui/src/ui/panel.rs` | added `// design: allow[test/literal-size]` markers above lines 1513 and 1517 | upstream PR #3929 (`f9d5bcc614`) checked float RGB values (`0.12345679_f32`, `0.45..=0.55`) inside a test calling `by_role`, triggering `test/literal-size` |
| `crates/media-catalog/src/files.rs` | replaced `bytes.chunks_exact(2)` + `.remainder()` with `bytes.as_chunks::<2>()` | Rust 1.99 clippy `-D clippy::chunks-exact-to-as-chunks` failed on Windows `decode_path` |

## Hunks with the four required descriptions

### 1. `crates/ui-contract/src/runtime/keys/input.rs` (`7befdcb26f`)
1. **Role.** Maps raw platform/egui events into focus key batches and handles Space-hold activation releases (`route::space_held`) and pass splitting.
2. **Hunks (lines 133–201, 539–542, 762–845).** Preserves upstream `Arrival::at`, `ends_pass(ctx, viewport, batch, event)`, and `(batch, visible, later, split)` alongside the fork's `batch.space_release_pending` update on `KeyEvent::Release` (`!self.canvas_space`), `space_releases` pre-scan across `events`, and split-pass defer comment.
3. **If reverted.** Either upstream's viewport-scoped focus deferral (`ends_pass`/`split`) breaks or held Space activations fail to commit on release.
4. **How checked.** 14-crate fork pack (`craftlibs_fork_tests`): **4,632 + 129 passed, 0 failed** (`468.27s`); workspace suite: **22,340 passed, 0 failed**.

### 2. `crates/design-lint/src/workspace.rs` (`466d69537f`, line 88)
1. **Role.** Declares fixed-field public types exempt from `#[non_exhaustive]` so downstream modules can construct them via struct literals.
2. **Hunk.** Adds `"UnderlineFrame"` to `CLOSED`.
3. **If reverted.** `craft-design-lint::workspace mapped_crates_have_no_findings` fails with `error[api/non-exhaustive]` at `crates/ui-widgets/src/tabs/underline.rs:7`.
4. **How checked.** `cargo test -p craft-design-lint --all-targets`: **28 passed, 0 failed** (`104.04s`).

### 3. `crates/color-ui/src/ui/panel.rs` (`466d69537f`, lines 1513, 1518)
1. **Role.** Verifies HDR float RGB channel typing and SDR slider track clamping in `exact_rgb_panel_rows_keep_native_precision_and_the_sdr_track_with_percent_set`.
2. **Hunk.** Places two `// design: allow[test/literal-size]` annotations directly above the float RGB value assertions without modifying test inputs or assertions.
3. **If reverted.** `craft-design-lint::workspace mapped_crates_have_no_findings` fails on `test/literal-size` at lines 1513 and 1517.
4. **How checked.** `cargo test -p craft-design-lint --all-targets`: **28 passed, 0 failed**; workspace suite: **22,340 passed, 0 failed**.

### 4. `crates/media-catalog/src/files.rs` (`466d69537f`, lines 45–50)
1. **Role.** Decodes Windows UTF-16LE path byte buffers stored in the media catalog index.
2. **Hunk.** Uses `let (chunks, remainder) = bytes.as_chunks::<2>();` and `chunks.iter().map(|&p| u16::from_le_bytes(p))`.
3. **If reverted.** `cargo clippy --workspace --all-targets -- -D warnings` fails on Rust 1.99 with `clippy::chunks-exact-to-as-chunks`.
4. **How checked.** `cargo clippy --workspace --all-targets -- -D warnings`: exit 0 (`17.2s`); workspace suite: **22,340 passed, 0 failed**.

## All 15 kept files differing from both parents

| file | delta vs `7befdcb26f^2` (`upstream/main`) |
|---|---|
| `Cargo.lock` | `4 +-` (regenerated workspace lock entries) |
| `crates/color-ui/src/ui/picker/channel.rs` | `2 +` (`UnitsCell` spacing preserved alongside upstream changes) |
| `crates/draw/src/ui/pen/bezier/model.rs` | `1 +` (`reads` overlay counter comment kept) |
| `crates/font-manager/src/picker.rs` | `7 +-` (`FontClass::classify` signature preserved) |
| `crates/font-manager/src/picker/rows.rs` | `38 +++++++---` (Japanese sample / custom row display rules kept) |
| `crates/font-manager/tests/it/picker.rs` | `30 +` (`classifies_japanese_and_cjk_families` trial kept) |
| `crates/pages/tests/it/views.rs` | `20 +` (`the_reading_view_turns_a_column_on_space_and_enter` kept) |
| `crates/ui-contract/src/runtime/egui/text_edit.rs` | `2 +-` (`text_ink` color range re-exports kept) |
| `crates/ui-contract/src/runtime/keys.rs` | `5 +` (`space_released`, `space_release_pending` fields kept) |
| `crates/ui-contract/src/runtime/keys/input.rs` | `34 ++++++++-` (merged conflict: upstream `ends_pass`/`split` + fork Space release) |
| `crates/ui-contract/src/runtime/keys/route.rs` | `90 +++++++++++++++++++++++-` (`space_held` Space activation routing kept) |
| `crates/ui-contract/src/runtime/windows.rs` | `17 ++++-` (`Record::os_reported` held-button recovery gate kept) |
| `crates/ui-contract/tests/it/runtime/windows.rs` | `48 +++++++++++--` (injected held-button and undecorated resize tests kept) |
| `crates/ui-panels/src/rails/flyout.rs` | `5 +-` (fork import list merged) |
| `crates/ui-widgets/src/pickers/select.rs` | `4 +-` (`Select` Space/Enter activation keys kept) |

## Locks and egui/winit pins

- `egui` `[patch.crates-io]` in `Cargo.toml`: `https://github.com/storytold/egui.git` at `861d60a65c50850e995bbb3dcee7c1f3b06815f6` (matching `crates/craft/src/egui_fork.rs:6`).
- `winit` `[patch.crates-io]`: `https://github.com/storytold/winit.git` at `0dfcec0eb62fda5904137a63a6dd0c3d83295f45`.
