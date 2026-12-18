# 04 — Upstream code behind each resolution

## `crates/ui-egui/src/panels/panel_docking.rs` (conflict, `b88b7a7ad5`)

Upstream `faff58fc1d` rewrote the file; line 485 is the Blend mode grid line the fork hunk edits, and lines 264-266 are the new wrapped-toolbar field:

```rust
// upstream faff58fc1d crates/ui-egui/src/panels/panel_docking.rs:485
let blend_min = tokens.size.length.short.max(cx.text_width(TypeRole::Label, tl!("Normal")) + select_chrome);

// upstream faff58fc1d crates/ui-egui/src/panels/panel_docking.rs:264-266
/// The toolbar's grid while it is wrapped ([`toolbar_wrapped`]).
#[plain_data(assume = "craft-ui grid: plain widths and a count")]
toolbar_wrapped: Option<DockGrid>,
```

The fork hunk (from `9aa33bbb4b`) is `let blend_min = cx.text_width(TypeRole::Body, tl!("Normal")) + select_chrome;` — re-applied on top of upstream's file.

## `crates/ui-egui/src/prefs/prefs_ui/dialogs.rs` (`d19f9fdf80`)

Upstream's notifications page tests look the footer buttons up by their English labels (`Next`, `Cancel`, `Reset Section`):

```rust
// crates/ui-egui/src/prefs/prefs_ui/notifications_page_tests.rs:216, 443, 515
h.get_by_label(label).click();          // "Next"
h.get_by_label("Cancel").click();
h.get_by_label("Reset Section").click();
```

With the dialog previewing its draft language through the framework's `i18n.system_lang()` (the real locale), those labels are Japanese on a Japanese machine; `language_of` now resolves `auto` through `crate::i18n::system_lang()` as the app itself does (`Lang::from_pref`).

## `crates/ui-egui/src/app/commands.rs` (`67db5dc7fa`, `6eec87cec4`)

Upstream tests expect the app's `select.rect` reply to be `null` for a nonempty result:

```rust
// crates/ui-egui/src/marquee_no_pixels_warning_tests.rs:218
assert!(reply.is_null(), "nonempty ellipses and rectangular selections keep their reply");

// crates/ui-egui/src/marquee_intersect_empty_alert_tests.rs:123
assert!(reply.is_null(), "a nonempty intersect keeps its reply");
```

`app_reply` maps a summary object without `noPixels` / `noPixelsAbove50Percent` back to `Value::Null` on the app command path; the engine Session keeps the summary (`selection_commands_report_bounds_area_and_delta`).

## `crates/ui-egui/src/tools/gradient_ui/canvas_add_stop_tests.rs` (`071b52331b` in craft-libs)

```rust
// crates/ui-egui/src/tools/gradient_ui/canvas_add_stop_tests.rs:106
fn a_click_beside_the_start_adds_nothing() {
    // Measured: 18 px below and 5 px right of the start (100, 300).
```

Upstream craft-libs `639396c9` (`crates/draw/src/ui/gradient/gradient_overlay/parts.rs`: `ADD_SKIP = 13.0`, `ADD_SKIP_FROM = 8.0`, `add_band` polygon) is the behaviour this test requires; the fork ports its production half.

## `crates/ui-egui/src/tools/type_tool/localized_font_order_tests.rs` (`d9671b1eb8` in craft-libs)

```rust
// crates/ui-egui/src/tools/type_tool/localized_font_order_tests.rs:9, 119, 139
const KOREAN_NAME: &str = "제트브레인스 모노";
fn default_preferences_list_a_font_by_its_name_in_the_interface_language() {
    assert_eq!(shown(korean, ""), [KOREAN_NAME], "{korean}");
```

With the fork's default `show_font_names_in_english = true`, the Korean interface must still list the Korean name; craft-libs `shown_localized` now forces localized names for `ko` as it already did for `ja`.
