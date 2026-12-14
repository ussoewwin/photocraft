# 03 — Upstream Range & Verification Inventory (`v1.6.6`)

- **Upstream range:** `d5623f1339..69625b6dc5` (`1,737` commits of which `1,095` are non-merge commits, `712 files changed, 49047 insertions(+), 3439 deletions(-)`).
- **Kept files differing from both parents (`52`):** `.config/nextest.toml`, `ATTRIBUTION.md`, `Cargo.lock`, `Cargo.toml`, `NOTICE`, `apps/photocraft/src/single_instance.rs`, `crates/automation/src/rpc/tests.rs`, `crates/automation/src/server.rs`, `crates/engine-core/Cargo.toml`, `crates/engine-core/src/cmd.rs`, `crates/engine-core/src/cmd/edit_cmds.rs`, `crates/engine-core/src/cmd/print_cmds.rs`, `crates/engine-core/src/cmd/print_cmds/tests.rs`, `crates/engine-core/src/lib.rs`, `crates/engine-core/src/prefs.rs`, `crates/engine-core/src/prefs/tests.rs`, `crates/engine-paint/Cargo.toml`, `crates/engine-paint/src/cmd/retouch_cmds.rs`, `crates/engine/tests/it/main.rs`, `crates/format/src/atomic.rs`, `crates/format/src/atomic/tests.rs`, `crates/io/src/lib.rs`, `crates/ipp/Cargo.toml`, `crates/ui-egui/src/app.rs`, `crates/ui-egui/src/app/files.rs`, `crates/ui-egui/src/canvas.rs`, `crates/ui-egui/src/canvas/canvas_tool_menu.rs`, `crates/ui-egui/src/canvas/cursor_policy.rs`, `crates/ui-egui/src/canvas/document_windows.rs`, `crates/ui-egui/src/canvas/tools/mod.rs`, `crates/ui-egui/src/canvas/tools/move_tool.rs`, `crates/ui-egui/src/dialogs/file_ui/tests.rs`, `crates/ui-egui/src/dialogs/layer_style/tests.rs`, `crates/ui-egui/src/file_open/unreadable_alert_tests.rs`, `crates/ui-egui/src/input/hold_keys/tests.rs`, `crates/ui-egui/src/jobs_ui.rs`, `crates/ui-egui/src/lib.rs`, `crates/ui-egui/src/menus.rs`, `crates/ui-egui/src/panels/layers.rs`, `crates/ui-egui/src/panels/layers_tree.rs`, `crates/ui-egui/src/panels/toolbar.rs`, `crates/ui-egui/src/prefs/prefs_ui/tests.rs`, `crates/ui-egui/src/state.rs`, `crates/ui-egui/src/state/tool_options.rs`, `crates/ui-egui/src/tools/brush_cursor.rs`, `crates/ui-egui/src/tools/retouch_ui.rs`, `crates/ui-egui/src/tools/retouch_ui/bar.rs`, `crates/ui-egui/src/tools/retouch_ui/bar/heal.rs`, `crates/ui-egui/src/tools/tool_reset.rs`, `crates/ui-egui/src/tools/type_tool.rs`, `crates/ui-egui/src/tools/type_tool/font_picker_tests.rs`, `crates/ui-egui/src/tools/vector_ui/shapes.rs`.

## Verification Results (`ae2164caac`)

| Suite / Gate | Result | Duration |
|---|---|---|
| `photocraft_gates` | exit 0 | `1000.31s` |
| `photocraft_targeted_tests` | exit 0 (`5,169` passed / `12` skipped + `341` passed / `9,202` skipped) | `971.54s` |
| `photocraft_workspace_tests` | exit 0 (`24,416` passed, `6` slow, `2` flaky, `99` skipped) | `3971.99s` |
| `photocraft_panic_hunt` | exit 0 (`8` passed, `2` filtered out) | `70.85s` |
| `photocraft_test_corpus` | exit 0 (`1 + 38 + 1451 + 2 + 294 + 802 + 717 = 3,305` passed, `0` failed) | `1748.29s` |
| `photocraft_build_release` | exit 0 (`4/4` backup SHA-256 equal, CLI `0.24.6 (dev build, ae2164caa)`, smoke `EXITED: 0`) | `2362.72s` |
