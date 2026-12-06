# Upstream Code Citations & Resolution Details (`v1.5.7`)

## Conflict Resolutions (`photocraft`)

1. **`Cargo.toml`, `Cargo.lock`, `crates/engine-core/Cargo.toml`, `crates/ipp/Cargo.toml`**
   - Upstream updated pins toward `storytold/craft-libs` rev `a7fb3c3cd8e88628bf9edaf9ec07fb38c66b210e` (`photocraft` `Cargo.toml:14-31`, `crates/engine-core/Cargo.toml:22`, `crates/ipp/Cargo.toml:10`).
   - Redirected all `craft-libs` git pins to `ussoewwin/craft-libs` rev `8f00aad601dd848e5883c2f678378e855d749f1a`, matched `[patch.crates-io]` `egui*` to `craft::egui_fork::REV` (`f587623d46802985d60616a8fe0137913e8f16c9`), and set `winit` to `3fd7ae64762f82a73b78bd24f453f82c4291067d`.

2. **`crates/engine-core/src/prefs/tests.rs`**
   - Upstream added `workflow_presets_sharing_a_name_are_refused` (`prefs/tests.rs:1256-1273`, `#17777`) right alongside fork test `the_default_toolbar_lists_every_tool` and kept `p.type_.show_font_names_in_english` comment at `lines 33-38`. Both test groups were retained.

3. **`crates/ui-egui/src/canvas/document_windows.rs`**
   - Upstream added `ScreenModeReturn` and `DocumentWindow::new(title).first_placed(rect).overlay(...)` (`document_windows.rs:25-119`, `324-334`) while fork tracked `window_vid = Some(ui.ctx().viewport_id())` inside the `show(ui, |ui, cx| ...)` closure. Both were preserved cleanly.

4. **`crates/ui-egui/src/canvas/paint_tool.rs` & `crates/ui-egui/src/state/tool.rs` & `crates/ui-egui/src/tools/brush_cursor.rs`**
   - `paint_tool.rs`: upstream added `background_mouse_line` and `PointerButton`/`PointerKind` imports (`lines 11-108`) beside fork's brush cursor / stroke fields.
   - `state/tool.rs`: upstream added `Tool::EditToolbar` (`lines 82-86, 161-172`, `#17833`) alongside fork tools (`LaMaCleaner`, `SamSelect`).
   - `tools/brush_cursor.rs`: upstream added `RingTone`, `DARK_RING_LUMA`, and screen-pixel backdrop sampling (`lines 6-10, 138-161`); fork kept its cursor rendering adaptations and formatted in `a2a2258892`.

5. **`crates/ui-egui/src/canvas/tools/move_tool.rs`**
   - Upstream added `#19855` locked-layer drag (`Kind` variant + `CanvasHost` / `PointTypeGuides` / `Measure`, `lines 11-43`), resolved alongside fork's `clear_move_blocked()` handling and wrapped in `with_app` (`35731791ff`).

## Post-Merge Repair Root Causes (`4e169547fc`, `0c0b0729d1`)

### Icon Atlas UV Comparison (`tool_presets_row_icon_tests.rs`, `toolbar_quick_mask_icon_tests.rs`)
- Upstream `craft-libs` (`#4275`) packs SVG icons onto shared atlas pages, so two different SVG icons can share `mesh.texture_id` and differ only by `uv` bounds.
- Updated icon extractors (`tool_presets_row_icon_tests.rs:14`, `toolbar_quick_mask_icon_tests.rs:21`) to return `(TextureId, Rect)` from `Rect::from_points(&mesh.vertices.iter().map(|v| v.uv).collect::<Vec<_>>())`.

### Artboard `move_by_label` & `HandOff` (`artboard_tool.rs`, `artboard_smart_guides_tests.rs`)
- Upstream `craft-libs/crates/draw/src/ui/artboard/mod.rs:117,130,234` and `overlay.rs:34-37,468-481` (`#19827`) set `ArtboardRules::PHOTOSHOP.move_by_label = true`, where clicking inside an empty board hands off (`ArtboardEvent::HandOff`) rather than dragging the board.
- `artboard_tool.rs` (`lines 126-146`) now collects visible leaf `composite_bounds` into `ArtboardItem::content` and switches to `Tool::Move` on `ArtboardEvent::HandOff { .. }`, while `artboard_smart_guides_tests.rs:87-96` drags the board's label above the top-left corner (`corner.x + 12.0, corner.y - 10.0`).

### Layers Panel Filter Bar Geometry Consistency (`layers.rs`, `layers_tree.rs`)
- Upstream `layers_tree.rs` added `LayerFilterBar` / `fonts` scanning (`lines 101-143`, `#18326`).
- Because `crop_rows` drew `LayerFilterBar` outside `LayersPanel::filter_bar(false)` whereas `layers()` drew it inside `LayersPanel::Stack::header`, switching modes on `PressPhase::Down` shrank `LayersPanel`'s `Stack` by `28px` on Pass 0 and shifted rows upward under the still-active click (`crop_layers_panel_commit_tests`).
- Extracted `layers_tree::blend_modes_list(group, current)` (`layers_tree.rs:310`) and placed `LayerFilterBar` in the same external flow slot in `layers.rs:59-60` with `filter_bar(false)`, unifying `LayersPanel` geometry across both modes.

### Concurrent PSD Import Admission Lock Order (`crates/io/src/lib.rs`)
- `import_psd` (`crates/io/src/lib.rs:738-832`) retained `psd_gate::AdmissionGuard` across `text_import::prepare(&mut document, txt2.as_ref())` (`lib.rs:828`), which locks `photocraft_text::shared()`.
- When a test or caller held `photocraft_text::shared()` and spawned an independent flat-raster PSD import (which skips `text_import::prepare`), another concurrent cached-type import holding `psd_gate` while waiting for `photocraft_text::shared()` caused an ABBA lock-order stall exceeding 10s (`psd_import_file::native_psd_text_dependency_flat_raster_returns_with_engine_held`).
- Releasing `admission_guard` (`drop(admission_guard.into_inner());`) at `crates/io/src/lib.rs:831` once `psd_to_document_owned` pixel decoding finishes resolves the lock-order inversion cleanly.
