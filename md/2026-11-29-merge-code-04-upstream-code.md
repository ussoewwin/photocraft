# 04 - the upstream lines that forced each answer

Every line below was read from the merged tree, not from memory. The path and line are in
`D:\USERFILES\GitHub\craft-libs` at `38cd9c4d7`.

## The label rule (`8c807a9a0`)

`crates/ui-contract/src/contract/label/step.rs:524-527`:

```rust
pub(crate) fn show_leaf_in_flow<C: Show>(mut child: C, ui: &mut Ui) -> C::Output {
    let env = Env::of(ui);
    let named_by_scope = env.arena.is_none() && scope::label_container(ui.ctx()).is_some_and(|container| named_directly(&env, container));
    let shows = C::LABELLED_AFTER && child.shows_label() && child.common(crate::contract::Internal::new()).label != Label::Empty;
```

`crates/ui-contract/src/contract/label/step.rs:513-516`:

```rust
fn named_directly(env: &Env, container: Id) -> bool {
    env.flow_body.is_none_or(|flow| flow == sub(container, "layout"))
}
```

The doc above it (`step.rs:518-523`) states the rule: "A control in a row or grid inside the scope is part
of the field's arrangement ... the label names the group, and the control shows its own label."

Upstream's own trial, `crates/ui-widgets/tests/it/label/field_row.rs:16-42`, holds a `Field` with a `Row` of
two labelled check boxes and asserts that all three texts are painted.

## The memory API the units cell now uses

`crates/ui-contract/src/runtime/memory.rs:672`:

```rust
pub fn shown<T: Slot>(&mut self, id: Id) -> &mut T {
    self.slot::<SHOWN, T>(id)
}
```

`crates/ui-contract/src/runtime/memory.rs:907`:

```rust
pub fn sub(base: Id, tag: impl Hash + Debug) -> Id {
```

The fork's cell (`crates/color-ui/src/ui/picker/channel.rs`, `UnitsCell::update`) now calls
`*cx.core.memory.shown::<Option<(f64, u32)>>(first)` under `sub(cx.core.id, "units-first-click")`.

## The popover padding (`c0461c346`)

`crates/ui-widgets/src/popover/anchored.rs`, the commit's own message and diff: "Popover and CalendarPopover
pad their content by the new POPOVER_PAD, space.pad.regular, instead of space.pad.control ... Menus, popup
lists and OverlayUi::show keep POPUP_PAD, since their rows carry their own inset."

Measured consequence in `photocraft`: the Paper popover shows 14 of the 15 presets, so `Custom` - pushed
last by `crates/ui-egui/src/dialogs/file_ui/print.rs:193` - sits below the fold.

## The number field's label

`crates/ui-widgets/src/text/number.rs:263-266`:

```rust
/// A number field named `label`; empty text is `None`.
pub fn new(label: impl Into<Label>, value: Bind<'a, Option<f64>>) -> Self {
    Self::of(label, value)
}
```

Nothing on `NumberField` hides a label it was given, and the harness refuses a widget with no accessible
name ("1 widget(s) lack accessible name"), so the fork's row keeps both names and the trial counts two
paintings.
