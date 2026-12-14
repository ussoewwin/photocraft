# 04 — Upstream Code Behind Each Resolution (`v1.6.6`)

- **`crates/craft/src/egui_fork.rs:6` (`craft-libs`):**
  ```rust
  pub const REV: &str = "dab3e05b3ee4636814834c5d846e12ebcf133dc6";
  ```
- **`apps/photocraft/src/single_instance.rs:377-395, 704-738`:**
  Upstream introduced `SendError::{Retry, Unconfirmed}` and the `prepare_open` handshake in `send` / `claim_in`. Mapping `std::io::ErrorKind::ConnectionRefused` to `SendError::Retry(REFUSED.to_string())` keeps stale `instance.json` pruning in `claim_in` while preserving `SendError::Unconfirmed`.
- **`crates/format/src/atomic.rs:604-615`:**
  Upstream added `require_directory_flush: bool` to `publish_with` (`let durability = if require_directory_flush { flush } else { dir_synced(flush) };`) returning `Ok((written, durability))`. Normal saves pass `false` through `dir_synced`, preserving `ERROR_ACCESS_DENIED` handling in `dir_sync_unsupported`.
- **`crates/ui-egui/src/canvas/document_windows.rs:564-570`:**
  Upstream `#10893` added `.level(WindowLevel::Palette)` to `DocumentWindow::new(title).first_placed(rect)`. Keeping `window_vid = Some(ui.ctx().viewport_id());` inside the window closure preserves `app.move_viewport` cleanup on close.
- **`crates/ui-egui/src/dialogs/adjust_editors/ui_tests.rs:285-291` & `crates/ui-egui/src/dialogs/export_dialog/tests.rs:264-275`:**
  Upstream added explicit `Escape` preview-cancellation assertions in `color_lookup_picker_cycles_luts_with_the_mouse_wheel` and updated `a_remembered_pixel_size_out_of_scale_falls_back_to_the_percent` to `20_000 x 15_000` (`#13738`).
- **`crates/engine-core/src/prefs/toolbar_presets.rs:13-85` (`#14624`):**
  Upstream added `.tbr` toolbar presets and `every_tool_has_its_own_preset_key`, requiring every `ToolbarCustomization::tool_name` entry in `shell_commands::TOOLS` to map to a unique 4-byte key in `TOOL_KEYS` (`Sam3Select` -> `b"sam3"`, `LamaCleaner` -> `b"lama"`).
- **`crates/ui-egui/src/panels/layers.rs:111-114` & `crates/ui-egui/src/prefs/layer_filter_ui.rs:130` (`#11554`):**
  Upstream changed `layer_filter_ui::deselect_hidden` to return `Result<(), String>`, leaving `panels/layers.rs:113` ignoring the `Result` (`-D unused-must-use`).
- **`crates/ui-egui/src/prefs/prefs_ui/export_page_tests.rs:14-24, 40` (`#13783`):**
  Upstream added `export_page_tests` asserting English labels (`"Convert to sRGB"`, `"Quick Export Format"`) with a standalone `Harness` defaulting `interface.language` to `"auto"`.
