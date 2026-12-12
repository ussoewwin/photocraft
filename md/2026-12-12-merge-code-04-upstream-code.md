# 04 — upstream code behind each change

## 1. `craft-libs` `egui_fork::REV` (`crates/craft/src/egui_fork.rs:6`)

```rust
pub const REV: &str = "131f0f905fe8836407e92f2d7a3628133e2bcb6e";
```

## 2. `craft-libs` `input_hook` (`crates/ui-contract/src/runtime/keys/input.rs:927,972-973`, upstream `bb100acc47`)

```rust
    let (batch, (keyed, visible), later, split) = with(ctx, viewport, |stage| {
        ...
        let mut batch = Batch::default();
        let mut keyed = None;
```

## 3. `craft-libs` surface trials (`crates/ui-contract/src/testing/surface.rs:9-11`, upstream `bb100acc47`)

```rust
#[cfg(feature = "suite")]
#[crate::testing::trial]
fn active_surface_limits_restore_same_layer_and_release_on_return_and_unwind() {
```

## 4. `photocraft` `import_psd` (`crates/io/src/lib.rs:828`, upstream `6f2c920b2f`)

```rust
    text_import::prepare(&mut document, txt2.as_ref(), ctl).map_err(|_| IoError::Cancelled)?;
```

## 5. `photocraft` `open_print` (`crates/ui-egui/src/dialogs/file_ui/print.rs:156-159`, upstream `6f2c920b2f`)

```rust
    let cmyk = app.session.active().is_some_and(|state| state.doc.mode == photocraft_doc::ColorMode::Cmyk);
    if !cmyk && fields.text("colorHandling") == Some("separations") {
        fields.set("colorHandling", FieldValue::Text("photocraftManages".into()));
    }
```

## 6. `photocraft` `layers_hit` (`crates/engine-paint/src/cmd/pick_cmds.rs:27,134`, upstream `6f2c920b2f`)

```rust
fn layers_hit(doc: &Document, x: i32, y: i32, type_bounds: bool, pasteboard: bool) -> Vec<LayerId> {
...
    let hit = layers_hit(doc, x, y, true, true).into_iter().find(|id| {
```

## 7. `photocraft` `document_windows::extra_windows` (`crates/ui-egui/src/canvas/document_windows.rs:653-654`, upstream `6f2c920b2f`)

Upstream runs `layer_transfer::finish` once in `app/frame.rs:300` using `pointer_status(app, ctx)` across all floating viewports, rather than calling `finish` per window in `extra_windows`:

```rust
            view = after;
        });
```
