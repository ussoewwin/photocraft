# 02 — PhotoCraft Conflict Resolutions & Post-Merge Adaptations (`v1.6.6`)

## Merge Conflicts (`d8b42a086e`, 9 files)

1. `Cargo.toml`, `Cargo.lock`, `crates/engine-core/Cargo.toml`, `crates/ipp/Cargo.toml`: kept upstream manifest additions (`craft-ps`) and aligned all `49` `ussoewwin/craft-libs` pins to `7f0b3306fb3cc14b74819aeee89247a341d8b837`, `14` `egui` patches to `dab3e05b3ee4636814834c5d846e12ebcf133dc6`, `winit` to `60d49bec0ab21a0f085dd0f89587771d42fdeda4`, and refreshed `Cargo.lock` (`109` entries).
2. `apps/photocraft/src/single_instance.rs`: adopted upstream's `SendError::{Retry, Unconfirmed}` and `prepare_open` handshake in `send` and `claim_in`, while mapping `std::io::ErrorKind::ConnectionRefused` to `SendError::Retry(REFUSED.to_string())` and dropping `INFO_FILE` when `reason == REFUSED`.
3. `crates/format/src/atomic.rs`: adopted upstream's `require_directory_flush` durability branch (`if require_directory_flush { flush } else { dir_synced(flush) }`) and `Ok((written, durability))` return in `publish_with`, while retaining the fork's `ERROR_ACCESS_DENIED` handling in `dir_sync_unsupported`.
4. `crates/ui-egui/src/canvas/document_windows.rs`: kept fork `window_vid = Some(ui.ctx().viewport_id());` tracking inside upstream's `WindowLevel::Palette` `DocumentWindow` builder in `extra_windows`.
5. `crates/ui-egui/src/dialogs/adjust_editors/ui_tests.rs`: took upstream's expanded `Escape` preview-cancel and `hover_at(at)` assertions in `color_lookup_picker_cycles_luts_with_the_mouse_wheel`.
6. `crates/ui-egui/src/dialogs/export_dialog/tests.rs`: took upstream's updated `20_000 x 15_000` (`#13738`) test case for `a_remembered_pixel_size_out_of_scale_falls_back_to_the_percent`.

## Post-Merge Adaptations (`2990c89014`, `f5ad671557`, `ae2164caac`)

- `2990c89014` (`crates/ui-egui/src/panels/layers.rs:113`): bound `let _ = super::layer_filter_ui::deselect_hidden(app, &before);` after upstream `#11554` changed `deselect_hidden` to return `Result<(), String>` (`unused-must-use` under `-D warnings`).
- `f5ad671557` (`crates/engine-core/src/prefs/toolbar_presets.rs:27,48`): added `("Sam3Select", b"sam3")` and `("LamaCleaner", b"lama")` to `TOOL_KEYS` so `.tbr` preset round-trips (`#14624`) include both fork tools.
- `ae2164caac` (`crates/ui-egui/src/prefs/prefs_ui/export_page_tests.rs:19`): pinned `interface.language` to `"en"` in `export_page_tests::harness` so upstream `#13783` English UI label assertions pass on a Japanese locale machine without changing the app default.
