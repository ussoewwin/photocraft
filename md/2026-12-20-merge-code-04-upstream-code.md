# 04 — Upstream code behind each resolution (`v1.7.1`)

- **`crates/ui-egui/src/tools/brush_picker.rs:103` & `:523` (upstream `358366205d`)** — the fixed 280 x 360 chip popup opening the fork removed:
```rust
const CHIP_POPUP_SIZE: egui::Vec2 = egui::vec2(280.0, 360.0);
let picker = if props.size_and_hardness || props.compact.is_some() { picker } else { picker.centered_size(CHIP_POPUP_SIZE) };
```
- **`crates/ui-egui/src/conditional_mode_change_controls_tests.rs:16` / `:19` / `:31` / `:61` (upstream `358366205d`, from `13de1b7862`)** — the `pub(super)` helpers and kittest pointer `click` taken whole for the sibling trial modules:
```rust
pub(super) type H = Harness<'static, Box<PhotocraftApp>>;
pub(super) const LEFT: [&str; 4] = ["Bitmap", "Grayscale", "Duotone", "Indexed Color"];
pub(super) fn open_in(mut app: Box<PhotocraftApp>) -> (H, DialogId) { ... }
pub(super) fn click(h: &mut H, role: Role, label: &str) {
    h.get_by_role_and_label(role, label).click();
    h.run_steps(3);
}
```
- **`crates/ui-egui/src/prefs/prefs_ui/tests.rs:2575` / `:2578` (upstream `b96e367c08`, #25953)** — the label rename the fork prefs tests had to re-adopt:
```rust
let order = ["Appearance", "Appearance Mode", "Canvas color", "Presentation", "UI Language", "UI Font Size", "UI Scaling", "Options"];
let ends: Vec<f32> = ["Appearance Mode", "UI Language", "Notification Duration (seconds)"].iter().map(|name| at(name).right()).collect();
```
- **`crates/ui-egui/src/prefs/prefs_ui/presentation_labels_tests.rs:32` / `:35` (upstream #25953)** — the new trial whose first-match reads hit the AppearanceGroup row:
```rust
let tops: Vec<Option<f32>> = ["UI Language", "UI Font Size", "UI Scaling"].iter().map(|name| top(name)).collect();
assert!(tops.windows(2).all(|pair| pair[0] < pair[1]), "in this order, top to bottom: {tops:?}");
```
- **craft-libs `crates/ui-patterns/src/patterns/preferences/appearance/group.rs:71` (`87000f695df2`)** — the AppearanceGroup row that paints `UI Font Size` above the Presentation row:
```rust
text_size: "appearancePage.textSize" = "UI Font Size";
```
- **Cross-repo `egui` rev (craft-libs `4ee84199ce`):** `craft::egui_fork::REV = 600b52a40c0198f45567e3768eb359182aae7675`; `winit = 60d49bec0ab21a0f085dd0f89587771d42fdeda4`.
