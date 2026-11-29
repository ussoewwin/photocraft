# The upstream code behind each answer

Each item quotes the upstream line that forced a fork answer, with its path, what it does, why it broke the
fork and what the fork did.

## 1. `craft-libs` `crates/ui-contract/src/runtime/egui/text_edit.rs:3` (at `1abc877a4`)

```rust
use crate::runtime::egui::text_ink::{COLORED_TEXT_LIMIT, ColorRange, ColorRanges, RangeInk};
```

The file is layer 2 and upstream now defines the four colour names in `runtime/egui/text_ink.rs`; the fork's
`primitives/color_ranges.rs` still defined them at layer 3, and `primitives` re-exported them beside
`text_ink`'s copies. Two types with the same names made `text_adapter.rs` hand one to the other.

**The fork's answer.** The duplicate file is gone; `primitives/mod.rs` re-exports `text_ink`'s four names,
and `primitives/text_input.rs` takes upstream's side (no re-export).

## 2. `craft-libs` `crates/ui-contract/src/runtime/egui/memory.rs` (at `1abc877a4`)

```rust
pub(crate) fn take<T: Any + Send + Sync>(ctx: &Context, id: Id) -> Option<T>
pub(crate) fn peek_copy<T: Any + Copy + Send + Sync>(ctx: &Context, id: Id) -> Option<T>
pub(crate) fn put<T: Any + Clone + Send + Sync>(ctx: &Context, id: Id, value: T)
```

Upstream's own `color-ui` still reads temp entries through `ctx.data_mut(..)`, `ctx.data(..)`,
`get_temp` and `insert_temp`; the design lint's `contract/memory` rule names six sites in
`crates/color-ui/src/ui/picker/channel.rs` for it.

**The fork's answer.** `channel.rs` goes through `runtime::egui::memory` (`take`, `peek_copy`, `put`), and
those three helpers are public so a crate above the runtime can reach them. The lint reports zero findings.

## 3. `photocraft` `crates/ui-egui/src/tools/vector_ui/shapes.rs` (at `84263cf4c`)

```rust
ShapeGeometry::Triangle { rect, corner_radius } if *corner_radius > 0.0 => {
    json!({"kind": "triangle", "rect": box_of(rect), "cornerRadius": corner_radius})
}
ShapeGeometry::Triangle { rect, .. } => json!({"kind": "triangle", "rect": box_of(rect)}),
```

Upstream writes the same JSON as the fork in two arms; the fork's single arm omits `cornerRadius` when it is
zero and adds it otherwise.

**The fork's answer.** The fork's arm is kept: the document bytes are identical for every shape either side
can produce.
