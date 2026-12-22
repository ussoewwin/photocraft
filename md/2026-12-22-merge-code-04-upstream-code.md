# 2026-12-22 — Upstream Code Behind Each Resolution (`v1.7.2` / craft-libs `v1.3.7`)

## 1. Suite Appearance & Catalog/Dialog Upstream Adoption (`0134e4b25d`)

- `crates/ui-egui/src/app/framework.rs:21,384,673,720`: upstream replaced per-app `photocraft_scope()` with `Scope::Suite` (`appearance_view() -> Option<SuiteView>`), added `ModalBackdrop::Clear`, and keyed `catalog_rows_at` on `(actions_rev, prefs_rev, lang)`.
- `crates/ui-egui/src/menus/invoke.rs:3,1373-1375`, `crates/ui-egui/src/menus/tests.rs:40,50-51,59-60`, `crates/ui-egui/src/menus/appearance_menu_trials.rs:5-111`, `crates/ui-egui/src/prefs/prefs_ui/custom_rows.rs:18,129,1158-1159`, `crates/ui-egui/src/prefs/prefs_ui/presentation_labels_tests.rs:1,36,53,63,72`: upstream retired forked `Scope::App` / local workarounds in favor of `SuiteView`, `AppearanceGroup::text_size(false)` (Presentation `UI Font Size` `#26502`), and suite-scoped controls.
- `crates/ui-egui/src/canvas/canvas_tool_menu/pen_dialogs.rs:62,174`: upstream defaulted `define_custom_shape` to `"Shape 1"` with `.select_on_focus()` and `.opens_on_field(key == "edit.defineCustomShape")`.
- `crates/ui-egui/src/canvas/tile_overlay.rs:144,206`: upstream adopted `cx.tokens.color.text.on_picture`.
- `crates/ui-egui/src/i18n.rs:100`: kept fork `JAPANESE_FONT_SAMPLE` alongside upstream removal of obsolete `settingsPage.integrations`.

## 2. Missing-Script Fallback Stack (`fca7c1d02a`)

- `crates/ui-egui/src/theme.rs:992-997`: `ui_fonts` builds `craft_faces` and extends it with `crate::cjk_fonts::uncovered_script_faces()`. During the merge `--theirs` dropped `.extend(crate::cjk_fonts::uncovered_script_faces())`, causing `text::cjk_fonts::tests::a_script_no_craft_face_draws_has_a_face_on_the_first_pass` to panic on Tamil `"த"` (`U+0BA4`).

## 3. Brush Preset Chip Picker Sizing & Resize Reopen (`2488e26438`, `fca7c1d02a`)

- `craft-libs/crates/ui-patterns/src/patterns/presets/picker.rs:656-672`: upstream `photocraft#26408` wired `Align::Center`, `opening_size`, and `resize_from_start` inside `(centered_size, Place::Anchored)` only.
- `crates/ui-egui/src/brush_picker_anchor_tests.rs:42-52`: fork test requires fresh opening `pop.min.x == chip.min.x`, `pop.width() > 340.0`, `pop.height() > 361.0`.
- `crates/ui-egui/src/brush_picker_resize_tests.rs:25-65`: upstream `#26308` / `#26408` require room to grow downward by `+120` points and reopening centered (`Align::Center`) after right-edge widening.
- `crates/ui-egui/src/tools/brush_picker.rs:519-522` + `craft-libs` `2488e26438`: `PresetPicker::start_size` + `BrushPresetPicker::start_size(egui::vec2(384.0, 480.0))` keeps `CHIP_POPUP_SIZE` and `centered_size(` absent while opening `Align::Start` at `384x480` on unsaved state and centered (`Align::Center`) once `has_saved_placement_size` is true.
