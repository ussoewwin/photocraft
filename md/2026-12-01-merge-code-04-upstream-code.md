# The upstream lines behind each change

For each place where the two sides met, the upstream line quoted with its path and line number (as upstream
has it in this range), what it does, and why the fork answered as it did.

## craft-libs

### 1. `crates/raster3d/src/raster.rs:261`

```rust
fn crossing_f64(a: ([f64; 4], [f64; 3]), b: ([f64; 4], [f64; 3]), da: f64, db: f64) -> ([f64; 4], [f64; 3]) {
```

Upstream moved the barycentric crossing into one function and calls it at `:249` and `:324`. The fork's copy
of this file had the crossing inline. The merge takes upstream's function and its calls, because the fork's
version differed only in where the arithmetic sat, and the fork's values are what the calls pass.

### 2. `crates/ui-contract/src/runtime/focus/policy.rs:406`

```rust
Input::Pointer => (KeepKeys::None, ActivateKeys::Both, OwnerClass::Widget),
```

Upstream made Space an activation key for every pointer control, beside Enter. The fork's design was the
opposite: Space activated only a stop that named it (`with_space_activation`). Both cannot hold, so the
answer is upstream's default for the stop that names nothing, and the fork's constructors stay for the stops
that do name Space. Both constructors are present in the merged file (`with_space`, `with_space_activation`),
and upstream's own `:443` `pub const fn with_shift_tab_leaves(mut self) -> Self` sits beside them.

Measured effect: the fork's `key_trials` trial that asked "does a default pointer control answer Space"
expected 0 and now measures 1. It was changed to 1, with the reason in the test text.

### 3. `crates/ui-contract/src/runtime/keys.rs:183`

```rust
releases: Vec<Released>,
```

and `:238` `struct Released {`. Upstream now routes a key's release to the focused component as its own
intent, with the release's place among the frame's events. The fork's Space hold needs the same release, so
the merged `Batch` carries both: upstream's `releases` and the fork's `space_released` /
`space_release_pending`.

### 4. `crates/ui-contract/src/runtime/keys/input.rs`

Upstream's reading of a release, and the fork's branch that turns a bare Space release into
`batch.space_release_pending = true` when the canvas does not own Space. The merge keeps both: the file
holds upstream's strip and the fork's eleven added lines. The four upstream lines the merged file lacks are
the ones upstream wrote before its own release handling, which the fork's branch replaces.

### 5. `crates/ui-widgets/src/buttons/button.rs:13`

```rust
use crate::style::{ComponentStyle, DataColor, FocusLook, IconLook, Ink, StyleColor, StyleCx, SurfaceLook, TextLook, TypeRole};
```

Upstream added `Ink`; the fork's line carried the rest. Both imports are kept, which is the whole change to
this file.

### 6. `crates/settings/src/migrate.rs:67`

```rust
pub type LegacyInput<'a> = Result<Option<&'a [u8]>, &'a std::io::Error>;
```

Upstream's settings store now takes ordered inputs, so a reader sees the path and the error of each file
rather than one byte slice. This is why photocraft's `parse_legacy_prefs` changed (below).

## photocraft

### 7. `Cargo.toml:15`

```toml
craft = { git = "https://github.com/storytold/craft-libs", rev = "4ed3d95b0f244b2b10d5f167183658f38f73594d", default-features = false }
```

Upstream's pin for this range. The fork's 42 such lines name its own merge commit instead
(`f3f4b0039ce9145af5fdabaaf12c8825b1ddd5fa`), which is the craft-libs tree carrying upstream's range plus the
fork's code. Taking upstream's rev would drop every fork change in craft-libs.

### 8. `crates/ui-egui/src/canvas/tests.rs:1195`

```rust
/// #18368: the Crop frame belongs to the active document. Another document on screen beside it (a floating window, a
/// tiled pane) shows none, so a drag on it where the active frame's corner would land leaves the frame alone; the same
/// drag on the active document's canvas resizes the frame.
```

and `:1199` `fn a_drag_on_another_documents_canvas_leaves_the_crop_frame_alone() {`. Upstream's trial arrives
in a file the fork also changed (the fork's tile trial). Both trials are kept.

### 9. `crates/ui-egui/src/tools/brush_cursor.rs:140`

```rust
.caps_lock_precise(true);
```

Upstream made the brush cursor honour Caps Lock precisely. The fork's `badge` call sits in the same
expression chain, so the merged line carries both.

### 10. `crates/ui-egui/src/tools/tool_reset.rs:227`

```rust
Tool::MagicWand => reset!(tolerance, anti_alias, contiguous, magic_wand_sample_size),
```

Upstream's Magic Wand gained a Sample Size option and resets it with the rest. The fork's
`quick_selection_mode` belongs to the same reset block, so both are reset together.

### 11. `crates/engine-core/src/prefs/saved.rs:109`

```rust
pub fn parse_legacy_prefs(bytes: &[u8]) -> std::result::Result<(SavedPrefs, Vec<craft::settings::SectionError>), String> {
```

Upstream's signature, which the fork's `LegacyFile` call site could no longer satisfy once
`craft::settings::migrate` took ordered inputs. The merged file reads:

```rust
pub fn parse_legacy_prefs(
    files: &[craft::settings::migrate::LegacyInput<'_>],
) -> std::result::Result<(SavedPrefs, Vec<craft::settings::SectionError>), String> {
    let [Ok(Some(bytes))] = files else { return Err("missing or unreadable legacy preferences".into()) };
```

One input is the legacy file; zero or several are refused, as before, and the refusal names the condition.
The call site passes `paths`.

### 12. The text editor host

Upstream's trait carries `TextReplacement`, `CaretAffinity`, `line_step` and `line_edge`; the fork's host
implemented the older shape (a line index and a count). `66bcecde0` moved the host to the four-argument
form; `24ad630be` corrected the doc comment that still named the old one. The behaviour is unchanged: the
same replacement, at the same place, with the caret's affinity now said explicitly.

## What the fork did not take

Nothing upstream added in this range is dropped except where the fork's own code occupies the same lines,
and those are listed above: `policy.rs`'s pointer default had to give way to the fork's explicit Space (and
upstream's default is kept for the unnamed stop), and `input.rs`'s pre-release lines gave way to the fork's
Space branch. Every such file is named in documents 01 and 02.
