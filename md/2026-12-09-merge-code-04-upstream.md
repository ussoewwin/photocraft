# Upstream code behind each change

Each adaptation, the upstream lines that forced it (quoted with path:line), what they do, why they
broke the fork, and the fork's answer.

## 1. `lift` made private, `lift_checked` added

`crates/engine-core/src/cmd/edit_cmds.rs:231`

```rust
fn lift_checked(src: &Surface, sel: Option<&Surface>, canvas: Rect, check: &dyn Fn() -> Result<()>) -> Result<Clip> {
```

What it does: splits `lift` into a thin wrapper and a cancellable body that calls `check` before
each batch of tiles, so a cancelled Copy stops early.

Why it broke the fork: upstream made `lift` private because only its own module called it; the fork
calls it from `crates/engine-core/src/cmd/layer_copy_cmds.rs` (cross-document copy).

Answer: upstream's `lift` + `lift_checked` adopted, `pub(crate)` restored on `lift` only.

## 2. `move_drop` on the app state

`crates/ui-egui/src/app.rs:79`

```rust
move_drop: None,
```

What it does: holds the last Move drag's release so only the differing rects redraw
(`move_ui::MoveDrop`).

Why it broke the fork: the fork's own `move_blocked*` fields and `clear_move_blocked` live in the
same struct and initialiser.

Answer: both kept — the fork's fields beside `move_drop`; `clear_move_blocked` stays in `app.rs`.

## 3. `tool_states` rewritten

`crates/ui-egui/src/app/framework.rs:699`

```rust
fn tool_states(app: &PhotocraftApp, name: &'static str) -> Arc<SourceStates> {
```

What it does: always sets the translated title (for English the translation is the label) and keys
the derived states on the language code, replacing the fork's conditional variant.

Why it broke the fork: the fork carried a second function (`build_tool_states`) with the same job.

Answer: upstream's function taken; the fork's duplicate removed.

## 4. Tip-cell feedback and ring tone

`crates/ui-egui/src/tools/brush_cursor.rs:368`

```rust
app.tip_cell = Some(crate::tools::brush_feedback::TipCellOutline { cell, round, boxed });
```

What it does: when the framework hides the pointer for a cell as wide as the crosshair, the tool
records the cell so the canvas draws it.

Why it broke the fork: the fork's Quick Selection badge and its `.badge(bar_badge)` chain sat in the
same branch, and upstream's new block replaced the return path.

Answer: upstream's block kept, `.badge(bar_badge)` added to the same builder chain as `.tone(tone)`.

## 5. Preview row pairing

`crates/ui-egui/src/dialogs/filter_dialog.rs:516`

```rust
.beside_next()
```

What it does: places the next parameter row beside the shape preview.

Why it broke the fork: the fork had removed `.full_width().beside_next()` and moved the pairing onto
the name row; upstream removed `.full_width()` and kept `.beside_next()`, so the fork's workaround
became a double pairing.

Answer: upstream's row taken; the fork's `.beside()` workaround removed.

## 6. Caret at a soft wrap

`crates/ui-egui/src/tools/type_tool/host.rs:181`

```rust
g.l.caret_with_shift(byte, shift())
```

What it does: resolves the caret's line at a soft wrap with the text shift applied.

Why it broke the fork: the fork carried a hand-written affinity scan for the same case.

Answer: upstream's call taken; the fork's scan removed.

## 7. Layer thumbnails default to Small

`craft-libs/crates/layers/src/ui/options/mod.rs:77` (`af1bdbc222`, "Layers panel: fitted thumbnails,
Small by default")

```rust
thumbnail_size: ThumbSize::Small,
```

What it does: the layers panel now defaults to Small thumbnails.

Why it broke the fork: two fork tests asserted the old Medium default.

Answer: the expectations changed to Small (repair `8f357d710d`); no production code changed.

## 8. Edge-reveal strips inside the body rect

`craft-libs/crates/ui-shell/src/shell/app_shell.rs:988`

```rust
regions.body = clear_strips(regions.body, cx.rect, start, end, rtl);
```

What it does: clears the 10 px edge strips inside the body rect it already reports.

Why it broke the fork: the fork's Shift+Tab test asserted a 10 px shift between the two hidden
states; that shift no longer exists.

Answer: the assertion returns to equality between the two states (repair `8f357d710d`).

## 9. Test expectations replaced by upstream's

`crates/ui-egui/src/canvas/tools/momentary_zoom_scrubby_tests.rs`,
`control_ui_pointer_zoom_tests.rs`, `info_tool_hint_tests.rs`,
`polygon_lasso_close_cursor_tests.rs`, `tools/move_mods/tests.rs`.

What upstream changed: the Scrubby Zoom start threshold, the Info panel's hint layout (a
`grow_info_group` helper), the polygon lasso's Ctrl→Move cursor (#19882), and the nudge ladder
(12 rows, 0.1 % floor).

Why it broke the fork: the fork had adapted the same expectations for craft-libs v1.2.5.

Answer: upstream's versions taken whole.

## 10. New workspace dependencies

`crates/engine-core/Cargo.toml`, `crates/ipp/Cargo.toml`: upstream added `craft-pcraft-tip`
(`package = "craft-pcraft-format"`) and `craft-ipp`. Why it broke the fork: the lines were absent on
the fork's side of the conflict. Answer: the lines kept, source rewritten to
`ussoewwin/craft-libs@933fb49765`.
