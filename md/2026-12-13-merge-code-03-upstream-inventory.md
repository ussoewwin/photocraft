# 03 — Upstream Range & Verification Inventory (`v1.6.5`)

- **Upstream range:** `636c71b708..f58d30c047` (`371` commits behind at preflight, `267 files changed, 17132 insertions(+), 1153 deletions(-)`).
- **Kept files differing from both parents (`24`):** `ATTRIBUTION.md`, `Cargo.lock`, `Cargo.toml`, `crates/engine-core/Cargo.toml`, `crates/engine-core/src/install.rs`, `crates/engine-core/src/lib.rs`, `crates/engine-core/src/prefs.rs`, `crates/engine-paint/src/cmd/pick_cmds.rs`, `crates/engine-paint/src/cmd/retouch_cmds.rs`, `crates/engine/src/install/command_ids.txt`, `crates/ipp/Cargo.toml`, `crates/ui-egui/src/app.rs`, `crates/ui-egui/src/canvas/document_windows.rs`, `crates/ui-egui/src/canvas/tools/move_tool.rs`, `crates/ui-egui/src/dialogs/file_ui/print.rs`, `crates/ui-egui/src/jobs_ui.rs`, `crates/ui-egui/src/lib.rs`, `crates/ui-egui/src/menus.rs`, `crates/ui-egui/src/menus/view_cmds/arrange.rs`, `crates/ui-egui/src/panels/layers_tree.rs`, `crates/ui-egui/src/tools/retouch_ui.rs`, `crates/ui-egui/src/tools/retouch_ui/bar/heal.rs`, `crates/ui-egui/src/tools/type_tool.rs`, `crates/ui-egui/src/tools/vector_ui/shapes.rs`.

## Verification Results (`92f5bdc2b4`)

| Suite / Gate | Result | Duration |
|---|---|---|
| `photocraft_gates` | exit 0 | `285.39s` |
| `photocraft_targeted_tests` | exit 0 (`4,887` + `317` passed) | `498.56s` |
| `photocraft_workspace_tests` | exit 0 (`23,196` passed, `6` slow, `1` flaky, `99` skipped) | `2062.15s` |
| `photocraft_panic_hunt` | exit 0 (`8` passed) | `65.29s` |
| `photocraft_test_corpus` | exit 0 (`1 + 38 + 1379 + 1 + 283 + 799 + 716 = 3,217` passed) | `1494.35s` |
| `photocraft_build_release` | exit 0 (`4/4` backup SHA-256 equal, CLI `0.24.6 (dev build, 92f5bdc2b)`, smoke `EXITED: 0`) | `2118.68s` |
