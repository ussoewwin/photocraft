# The upstream lines behind each change

Exact upstream lines (with repository path and line numbers) that drove each conflict resolution and post-merge adaptation.

## craft-libs

### 1. `crates/ui-contract/src/runtime/keys/input.rs:539,762`

```rust
fn ends_pass(&self, ctx: &Context, viewport: ViewportId, batch: &Batch, event: &KeyEvent) -> bool {
...
let (batch, visible, later, split) = with(ctx, viewport, |stage| {
```

Upstream added `viewport` to `ends_pass` and returned `split` from `with(...)`. Keeping upstream's signature and return tuple alongside the fork's `space_releases` / `space_release_pending` tracking preserves both behaviours.

### 2. `crates/ui-widgets/src/tabs/underline.rs:7` & `crates/design-lint/src/workspace.rs:88`

```rust
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UnderlineFrame {
    pub rect: Rect,
    pub moving: bool,
}
```

Upstream PR #4678 builds `UnderlineFrame` via struct literals in `crates/ui-widgets/tests/it/tab_underline.rs:12`. Adding `"UnderlineFrame"` to `CLOSED` in `crates/design-lint/src/workspace.rs:88` satisfies `api/non-exhaustive` without modifying upstream's struct or callers.

### 3. `crates/color-ui/src/ui/panel.rs:1513,1517`

```rust
assert_eq!(after.r, 0.12345679_f32, "native component precision is independent of the stored percent setting");
...
assert!((0.45..=0.55).contains(&host.get().r), "the Float RGB track still selects SDR components");
```

Upstream PR #3929 (`f9d5bcc614`) asserts normalized float RGB channel values inside a test containing `by_role` (which puts it in `craft-design-lint`'s `SHOWS` list for `test/literal-size`). Annotating both assertions with `// design: allow[test/literal-size]` clears `craft-design-lint` while keeping upstream's assertions intact.

### 4. `crates/media-catalog/src/files.rs:45`

Upstream used `bytes.chunks_exact(2)` in `#[cfg(windows)] fn decode_path`. Rust 1.99 clippy enforces `-D clippy::chunks-exact-to-as-chunks`; rewriting with `bytes.as_chunks::<2>()` clears clippy without any `#[allow(...)]`.

## photocraft

### 5. `crates/ui-egui/src/tools/type_tool/fonts.rs:106` (`76c64f19e`)

```rust
const PICKER_SCRIPTS: [FontScript; 13] = [
    FontScript::Latin,
    ...
    FontScript::Thai,
];
```

Upstream introduced Indic script filtering alongside the fork's `english_font_names(preference, language)`. Both definitions and their call sites (`font_state` line 156 and `FontSourceState::source` line 170) are retained.

### 6. `Cargo.toml` & `craft-libs/crates/craft/src/egui_fork.rs:6`

```rust
pub const REV: &str = "861d60a65c50850e995bbb3dcee7c1f3b06815f6";
```

`craft-libs` updated `egui` to `861d60a65c50850e995bbb3dcee7c1f3b06815f6` and `winit` to `0dfcec0eb62fda5904137a63a6dd0c3d83295f45`. `photocraft/Cargo.toml` updates all 42 `craft-libs` dependencies to `466d69537f3bdbeee325369e44df3d5c3b034bb6` and aligns `[patch.crates-io]` `egui`/`winit` revs to match `craft::egui_fork::REV`.

### 7. `craft-libs` PR #4055 (`ab87db1a15`) & CMYK test suites

```rust
// craft-libs crates/cms/src/profile.rs:547
if self.pcs == Pcs::Lab && self.class != ProfileClass::DeviceLink {
    for stage in &mut st {
        if let Stage::Clut(clut) = stage {
            clut.use_trilinear();
        }
    }
}
```

and `crates/cms/tests/fogra39.rs:340,439` (`grid_b2a: 49`, `assert!(worst <= 2.5)`). `craft-libs` PR #4055 (`ab87db1a15`, merged after `photocraft`'s upstream pin `fc3262f`) regenerated `craft-coated-fogra39.icc` with a 49³ BToA table, enabled trilinear interpolation on Lab-PCS destination CLUTs, and accounted for generated-black chroma during Oklab gamut clipping. That produced the 0.4–2.0% CMYK separation and `#00ffff` roundtrip deltas resolved across `convert_profile_fogra39_tests.rs`, `mode_cmds/tests.rs`, `paint_in_channel_cmds.rs`, `pattern_fill_psd.rs`, and the pinned FOGRA39 snapshot values in `color_replacement_cmyk_tests.rs`.
