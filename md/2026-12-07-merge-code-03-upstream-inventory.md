# Upstream & Dual-Modified Inventory (`v1.5.7` / `craft-libs v1.2.3`)

## Upstream Volume

- **`craft-libs` (`a9619090c014`, `7553bf9a80..bccf5694d9`)**: `1,011` total commits (`572` non-merge); `907` files changed (`+158,786 / -3,775`).
- **`photocraft` (`8c0b2de3f158`, `914cf666d9..418946bfbb`)**: `720` total commits (`421` non-merge); `441` files changed (`+28,872 / -1,858`).

## Dual-Modified Kept Files (`craft-libs`, 21 files)

1. `CHANGELOG.md`
2. `Cargo.lock`
3. `crates/automation/tests/it/control.rs`
4. `crates/automation/tests/it/synthetic.rs`
5. `crates/font-manager/src/picker.rs`
6. `crates/font-manager/src/picker/rank.rs`
7. `crates/font-manager/src/picker/rows.rs`
8. `crates/font-manager/tests/it/picker.rs`
9. `crates/pages/tests/it/views.rs`
10. `crates/print/src/lib.rs`
11. `crates/ui-contract/src/primitives/mod.rs`
12. `crates/ui-contract/src/runtime/egui/text_edit.rs`
13. `crates/ui-contract/src/runtime/keys.rs`
14. `crates/ui-contract/src/runtime/keys/input.rs`
15. `crates/ui-contract/src/runtime/keys/route.rs`
16. `crates/ui-contract/src/runtime/layout_memory.rs`
17. `crates/ui-contract/src/runtime/windows.rs`
18. `crates/ui-contract/tests/it/runtime/mod.rs`
19. `crates/ui-contract/tests/it/runtime/windows.rs`
20. `crates/ui-panels/src/rails/flyout.rs`
21. `crates/ui-widgets/src/pickers/select.rs`

## Dual-Modified Kept Files (`photocraft`, 39 files)

1. `.gitignore`
2. `Cargo.lock`
3. `Cargo.toml`
4. `README.md`
5. `crates/automation/src/server.rs`
6. `crates/engine-core/src/cmd.rs`
7. `crates/engine-core/src/cmd/edit_cmds.rs`
8. `crates/engine-core/src/lib.rs`
9. `crates/engine-core/src/prefs.rs`
10. `crates/engine-core/src/prefs/saved.rs`
11. `crates/engine-core/src/prefs/tests.rs`
12. `crates/engine-paint/src/cmd/retouch_cmds.rs`
13. `crates/engine/src/install/command_ids.txt`
14. `crates/engine/tests/it/main.rs`
15. `crates/ui-egui/src/app.rs`
16. `crates/ui-egui/src/canvas.rs`
17. `crates/ui-egui/src/canvas/canvas_tool_menu.rs`
18. `crates/ui-egui/src/canvas/cursor_policy.rs`
19. `crates/ui-egui/src/canvas/document_windows.rs`
20. `crates/ui-egui/src/canvas/paint_tool.rs`
21. `crates/ui-egui/src/canvas/tools/mod.rs`
22. `crates/ui-egui/src/canvas/tools/move_tool.rs`
23. `crates/ui-egui/src/canvas/tools/selection.rs`
24. `crates/ui-egui/src/dialogs/image_processor_settings_tests.rs`
25. `crates/ui-egui/src/file_dialog/tests.rs`
26. `crates/ui-egui/src/i18n.rs`
27. `crates/ui-egui/src/lib.rs`
28. `crates/ui-egui/src/panels/options_bar.rs`
29. `crates/ui-egui/src/panels/tool_commands.rs`
30. `crates/ui-egui/src/panels/toolbar.rs`
31. `crates/ui-egui/src/prefs/prefs_ui/tests.rs`
32. `crates/ui-egui/src/state.rs`
33. `crates/ui-egui/src/state/tool.rs`
34. `crates/ui-egui/src/state/tool_options.rs`
35. `crates/ui-egui/src/tools/brush_cursor.rs`
36. `crates/ui-egui/src/tools/retouch_ui.rs`
37. `crates/ui-egui/src/tools/tool_reset.rs`
38. `crates/ui-egui/src/tools/type_tool.rs`
39. `xtask/src/main.rs`

## Cross-Repo API & Pin Changes Forced by `craft-libs`

- `crates/craft/src/egui_fork.rs:6`: `pub const REV: &str = "f587623d46802985d60616a8fe0137913e8f16c9";`
- `crates/cms/src/profile.rs:552`, `crates/cms/tests/fogra39.rs:439`: CMS BToA trilinear / ink threshold lines carried across the range.
- Public API updates across `15` `craft-libs` files (`crates/automation/src/{agents/link.rs,control.rs,dialogs.rs,security.rs,synthetic.rs}`, `crates/behavior/src/{codec.rs,cursor.rs,geometry/snap.rs}`, and `crates/draw/src/ui/artboard/` `#19827` `move_by_label` + `HandOff`).
- SVG icon atlas packing (`craft-libs` `#4275`): SVG icons share atlas `TextureId` pages and distinguish glyphs by normalized quad `uv` coordinates.
