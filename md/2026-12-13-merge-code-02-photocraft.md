# 02 — PhotoCraft Conflict Resolutions & Post-Merge Adaptations (`v1.6.5`)

## Merge Conflicts (`cf7cec2280`, 6 files)

1. `Cargo.toml`, `Cargo.lock`, `crates/engine-core/Cargo.toml`, `crates/ipp/Cargo.toml`: aligned all `ussoewwin/craft-libs` pins to `3cbe523bb3dcc7461b4e6f5104c64636d7d0c568`, `egui` to `dab3e05b3ee4636814834c5d846e12ebcf133dc6`, `winit` to `60d49bec0ab21a0f085dd0f89587771d42fdeda4`, and refreshed `Cargo.lock` (`zip` `9.5.1 -> 9.9.0`).
2. `crates/ui-egui/src/canvas/tools/move_tool.rs`: kept fork `locked_layer`, `locked_hit_at`, `may_transfer`, `record_refused_press`, and `Kind::Refused` lock-prompt guard beside upstream `inside_document` and `Kind::Background(target)` conversion flow.
3. `crates/ui-egui/src/menus/view_cmds/arrange.rs`: kept fork `ArrangeCommands::TileAllVertically | ArrangeCommands::TileAllHorizontally` tabbed-pane split beside upstream `FloatInWindow` / `NewWindowForDocument` `initial_size` sizing and `FloatAllInWindows` `place_windows`.

## Post-Merge Adaptations (`be41496bbd`, `92f5bdc2b4`)

- `be41496bbd`:
  - `crates/ui-egui/src/canvas/tools/move_tool.rs`: moved `record_refused_press(app, p)` before the `Kind::Background(target)` early return so Background drags across documents still arm `layer_transfer`, and guarded `move_background_prompt::open` with `!crate::panels::layer_transfer::armed(app)`.
  - `crates/ui-egui/src/panels/layer_transfer/tests.rs`: updated `same_document_blocked_move_with_multiple_documents_shows_lock_message` to lock the painted layer (`layer.lockLayers` `position: true`) because upstream `Background` drags now open the conversion dialog (`move_background_convert_dialog_tests`).
- `92f5bdc2b4`:
  - `crates/ui-egui/src/dialogs/layer_style/tests.rs`: filtered `FieldKind::Heading` rows in `the_glow_page_rows_group_noise_under_opacity` (`craft-libs` `#8003`).
  - `crates/ui-egui/src/file_info_categories_tests.rs`: matched `Role::GenericContainer | Role::Group` in `camera_value_node`.
  - `crates/ui-egui/src/dialogs/export_dialog/tests.rs`: updated `export_as_opens_with_the_settings_used_last` to `ExportMetadata::Copyright` and `a_remembered_pixel_size_out_of_scale_falls_back_to_the_percent` to `8000x6000` (`Scale` up to `7500 %`).
  - `crates/ui-egui/src/dialogs/adjust_editors/ui_tests.rs`: closed the open `LutPicker` list with `Escape` before testing closed-field wheel commit in `color_lookup_picker_cycles_luts_with_the_mouse_wheel`.
