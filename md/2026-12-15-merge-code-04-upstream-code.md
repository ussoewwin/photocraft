# 04 — Upstream Code Behind Each Resolution (`v1.6.8`)

- **`crates/craft/src/egui_fork.rs:6` (`craft-libs`):**
  ```rust
  pub const REV: &str = "2bb73d8a200c75634e547460124e6ed1b280547f";
  ```
- **`craft-i18n.rev:1`:** `e56d26244bbac099bfd42e23fb12f78a4be418a7` (`Cargo.toml` pins `47` `ussoewwin/craft-libs` entries and `crates/engine-core/Cargo.toml` + `crates/ipp/Cargo.toml` pin `2` entries to `b095a51cf3d53ca53e1b82df53779aa5b6e87538`; `Cargo.lock` locks `111` `ussoewwin/craft-libs` packages).
- **`crates/engine-core/src/new_layer.rs:78-95` (`#17370`):**
  Upstream added `enabled(s)` and `mode_refusal(mode)` for Indexed Color, Bitmap, and Multichannel refusal alongside fork `NewLayerPosition::AboveClipGroup`.
- **`crates/ui-egui/src/menus/view_cmds/arrange.rs:82,152-155` & `crates/behavior/src/dock/windows.rs:152` (`craft-libs`):**
  `ArrangeSpace<ViewKey>` and `consolidate(&mut self, active: Option<&D>)` switched from `DocId` to `ViewKey`, requiring `front_key(app, idx)` in `TileAllVertically | TileAllHorizontally`.
- **`crates/ui-egui/src/panels/layer_transfer.rs:380`:**
  `pub fn over_tab(app: &mut PhotocraftApp, ctx: &egui::Context, view: ViewKey)` switched from `usize` document index to `ViewKey`, requiring `crate::state::ViewKey::first(src_doc)` in `a_blocked_press_does_not_transfer_after_another_document_becomes_active`.
- **`crates/ui-egui/src/prefs/prefs_ui/cursors_search_tests.rs:16,26-29` (`#19430`):**
  Upstream added `cursors_search_tests` querying `"Search settings"`, `"Cursors"`, and `"crosshair"` without setting `interface.language` in `harness()`.
- **`craft-libs/crates/draw/src/ui/shape/mod.rs:90` (PR #3023) & `crates/ui-egui/src/tools/shape_options.rs:234` (`#19758`):**
  Upstream `LINE_WEIGHT_RANGE` changed from `1.0..=10_000.0` to `0.0..=1000.0` (`bar_range_alert` checks `range.range == LINE_WEIGHT_RANGE`), making `"0"` valid and `"-1"` the out-of-range geometry input below `0.0`.
- **`craft-libs/crates/keymap/src/egui.rs:73-77` & `crates/keymap/src/chord.rs:450-452` & `crates/ui-egui/src/canvas/paint_mouse.rs:434-443` (`#19738`):**
  `WindowHost::inject_click` routes modifiers through `Mods::to_egui(platform)` -> `Mods::effective(platform)`, which folds `Ctrl` into `cmd` off macOS (`layer_pick_ui::is_gesture` opens `MenuKind::Layers` when `mods.cmd` is set), while `color_hud_press` consumes `Shift+Alt+Secondary` on `Tool::RectMarquee` and `Tool::Lasso` but not `Tool::EllipseMarquee`.
- **`crates/ui-egui/src/tools/type_tool/fonts.rs:147-149` & `craft-libs/crates/font-manager/src/picker/rank.rs:614-621`:**
  Fork `english_font_names(preference, language) = preference && !language.starts_with("ja")` and `shown_localized` preserve Japanese localized font names in Japanese interfaces regardless of `type.showFontNamesInEnglish`.
- **`crates/ui-egui/src/panels/options_bar/selection.rs:356`:**
  Upstream `#18178` introduced `command_states` and updated `select_and_mask`; `pub(crate)` visibility preserves fork selection-bar sharing.
- **`crates/gpu/tests/it/pipelines.rs:62-66`:**
  Upstream replaced `Compositor::try_new_with_format_threads` with `try_new_with_format_threads_on_backend(&device, info.backend, format, threads)` using `wgpu::Backend::Gl => 1`.
