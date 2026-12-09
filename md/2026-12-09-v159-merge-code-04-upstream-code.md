# Code-Level Conflict & Repair Analysis (`v1.5.9` / `craft-libs v1.2.5`)

## `craft-libs` Upstream Triggers & Repairs

- **`crates/atomic/src/tests.rs:1245-1248, 1263`** (`the_recovery_folder_is_flushed_before_the_file_is_written`): upstream adopted `std::fs::metadata(&p).ok().map(|m| m.len())` for Windows mandatory-lock compatibility alongside new `Hooked` fault-injection fields; took upstream whole (`28c66e8463`).
- **`crates/captions/src/ass.rs:219`** (`'\\' => out.push_str("\\{\\}")`): adopted upstream's converged ASS backslash escape; verified against `ffmpeg` in workspace tests.
- **`crates/ui-contract/src/runtime/keys/input.rs:159, 807, 815-816, 851, 886`**: kept fork Space-activation release tracking (`space_releases` / `batch.space_release_pending` / `ends_pass`) beside upstream `primary_drag_escape`.
- **`crates/ui-widgets/src/text/word_run.rs:296` (`ae4b72bd6f`)**: merged upstream `with_moves()` and fork `with_space_activation()` into `const KEYS: KeyUse = KeyUse::of(Self::INPUT).with_moves().with_space_activation();`.
- **`crates/ui-patterns/src/patterns/presets/named.rs:434` (`b850473458`)**: removed needless borrow `&key` -> `key` in `file_part(command).and_then(key)` for clippy.

## `photocraft` Conflict Triggers & Technical Resolutions

1. **Manifests & lockfile (`Cargo.toml`, `Cargo.lock`, `crates/engine-core/Cargo.toml`, `crates/ipp/Cargo.toml`)**: synced `44` workspace + `2` member + `103` lockfile entries to `ussoewwin/craft-libs` `b850473458`, `14` `egui` entries to `c4550042e06a4bb43b2c453464b21e247e295dff` (`= craft::egui_fork::REV`), and `winit` to `3fd7ae64762f82a73b78bd24f453f82c4291067d`.
2. **Convergence with upstream `#12925` (`QuickSelectionMode`)**: retired `#11837` `quick_selection_mode_bar_tests.rs`, `panels/options_bar/selection.rs::quick_selection_segments`, `tool_feedback::bar_mode`, `ToolOptions::quick_selection_mode: u8`, and `paint_tool.rs`'s `PaintState::drag: InsideSelectionDrag` / `PaintTool::drags_outline` wiring (noting `inside_selection_op` had already been retired in `#15449`, and `InsideSelectionDrag` remains in `selection.rs` for other selection tools) in favor of upstream `QuickSelectionMode`, `retouch_ui::bar::select::quick_mode`, and `retouch_ui::finish_stroke_with`; kept `cursor_policy.rs:75-85` + `brush_cursor.rs:340-382` bar-linked `BrushCursor::badge`, plus `Sam3Select` and `LamaCleaner` in `state/tool_options.rs`, `canvas/tools/retouch.rs`, `tools/retouch_ui.rs`, `tools/retouch_ui/bar/{sam3_select,select}.rs`, and `tools/tool_reset.rs` (`79a38feffa`, `5eea8c9192`).
3. **`crates/engine-core/src/prefs/saved.rs` (`lines 38-67`) & `crates/ui-egui/src/prefs/prefs_ui/tests.rs`**: adapted `parse_legacy_prefs` / `parse_legacy_slots` to `craft::settings::migrate::LegacyInput<'_>` while retaining fork `remap_legacy_window_ids`.
4. **`apps/photocraft/tests/windows_delay_loads.rs` (`lines 9-11`) & `crates/ui-egui/src/updates_ui.rs` (`lines 29-31`)**: converged `windows_delay_loads.rs` to `PRINT_ONLY` + `DELAY_LOADED = ["prntvpt.dll"]`, and kept `PHOTOCRAFT_NO_UPDATE_CHECK` guard beside `crate::os_window::selected_identity()`.
5. **`crates/ui-egui/src/{app/frame.rs:98, prefs/prefs_ui/save.rs:3}` (`767101e3ef`)**: switched `std::time::Instant` -> `web_time::Instant` so `cargo xtask wasm` compiles cleanly with `craft-libs` `crates/platform/src/clock.rs:6`.
6. **`crates/ui-egui/src/{dialogs/filter_dialog.rs:433-437,480, canvas/canvas_tool_menu/pen_dialogs.rs:59}` (`1e336bf9d5`)**: `__shapePreview` previously carried `.full_width().beside_next()`, making `show_across` (`Row::new().fill()`) wrap `Name` onto line 2 under `craft-libs` `v1.2.5`; removed `.full_width().beside_next()` and marked `"name"` `.beside()` so `Pass::line` sets `bare = true` on the unlabelled preview row (`96x96` picture stays left of `Name`).
7. **Cross-repo `craft-libs` test adaptations (`1e336bf9d5`)**:
   - `move_mods/tests.rs`: `ZoomScheme::PHOTOSHOP.min(12_000 x 12_000)` now returns `0.001` (`crates/behavior/src/canvas/zoom.rs:83`); updated `(lowest, 1000)` + `(1.0 / 6_000.0, 6000)`.
   - `momentary_zoom_scrubby_tests.rs` & `control_ui_pointer_zoom_tests.rs`: sent initial `12.0` pt start move before target scrub move (`ZoomDrag::START = 12.0`, `crates/ui-canvas/src/canvas/zoom_motion.rs:419`).
   - `dock_shift_tab_left_column_tests.rs`: accounted for 10 px start-side reveal strip under `Tab` vs end-side under `Shift+Tab` (`EDGE_REVEAL_STRIP = 10.0`, `crates/ui-shell/src/shell/reveal.rs:12`).
   - `polygon_lasso_close_cursor_tests.rs`: asserted `ToolIcon::Move` pointer under `Ctrl` without an open outline (`cmd_move_cursor`, `crates/imaging/src/ui/select/drag.rs:118`).
   - `info_tool_hint_tests.rs`: floated `info` (`window.panel.float`) so bottom hint lines stay unclipped inside the viewport.
