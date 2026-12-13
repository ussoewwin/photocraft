# 04 — Upstream Code Behind Each Resolution (`v1.6.5`)

- **`crates/craft/src/egui_fork.rs:6` (`craft-libs`):**
  ```rust
  pub const REV: &str = "dab3e05b3ee4636814834c5d846e12ebcf133dc6";
  ```
- **`crates/ui-egui/src/canvas/tools/move_tool.rs:396-410`:**
  Upstream `1d750baa1a` added `Kind::Background(target)` conversion on `crate::move_lock::blocked(app, standing_in)` when `!standing_in && mods == Mods::NONE && inside_document(app, p)`. Recording `record_refused_press(app, p)` before that return preserves cross-document `layer_transfer` while keeping `move_background_prompt::open` for same-document drags.
- **`crates/ui-egui/src/menus/view_cmds/arrange.rs:132-151`:**
  Upstream `f58d30c047` added `initial_size` sizing for `FloatInWindow | NewWindowForDocument` and `place_windows` for `FloatAllInWindows` around `run_arrange(...)`.
- **`craft-libs` `#8003` (`crates/imaging/src/layer_style/spec.rs`), `84acd8c6e6` (`crates/ui-patterns/src/patterns/form_dialogs/export/as_dialog.rs:793-794`), `#8431` (`crates/ui-widgets/src/pickers/select.rs:503-506`):**
  Upstream `craft-libs` added `FieldKind::Heading` group headers in `EffectSpec::photoshop`, raised `Export As` `Scale` to `7500 %` with `Metadata` `None`/`Copyright`, and changed open `Select` wheel behavior to preview-only until picked/closed.
