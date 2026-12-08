# Upstream Inventory & Dual-Modified File Audit (`v1.5.9` / `craft-libs v1.2.5`)

## Commit & Diff Counts

- **`craft-libs` (`d22f2af094..4583f8d7b6`, merge `28c66e846325`)**:
  - `2,475` total upstream commits (`1,585` non-merge listed by `git log --oneline --no-merges`)
  - `1,633 files changed, 134,034 insertions(+), 13,320 deletions(-)` (`^1..merge`)
- **`photocraft` (`6e4738d463..892970771c`, merge `512975e9a114`)**:
  - `916` total upstream commits (`517` non-merge listed by `git log --oneline --no-merges`)
  - `391 files changed, 25,236 insertions(+), 2,399 deletions(-)` (`^1..merge`)

## Cross-Repo Pin & API Surface Check

- **`craft-libs` pins**: `44` root `Cargo.toml` entries + `2` member entries (`crates/engine-core/Cargo.toml`, `crates/ipp/Cargo.toml`) and `103` `Cargo.lock` package entries pinned to `ussoewwin/craft-libs` `b850473458a59b75d7209d9d40819e4aa386950d`.
- **`egui` (`14` patches)** pinned to `c4550042e06a4bb43b2c453464b21e247e295dff` (`= craft::egui_fork::REV`); `winit` pinned to `3fd7ae64762f82a73b78bd24f453f82c4291067d`.
- **Upstream `craft-libs` API & behavior changes (`d22f2af094..4583f8d7b6`)**:
  - `cms_changed = False`; public signature changes in `craft-aaf` and `craft-asr` (`pub_api_files = 15`).
  - `crates/behavior/src/canvas/zoom.rs:83`: `ZoomFloor::shorter_side_within(pixels, least, most)` floors `ZoomScheme::PHOTOSHOP` at `0.001`.
  - `crates/ui-canvas/src/canvas/zoom_motion.rs:419`: `ZoomDrag::START = 12.0` (`#18681`).
  - `crates/ui-shell/src/shell/reveal.rs:12`: `EDGE_REVEAL_STRIP = 10.0`.
  - `crates/imaging/src/ui/select/drag.rs:118`: `cmd_move_cursor` shows `ToolIcon::Move` outside selections without an open outline.
  - `crates/settings/src/migrate`: `LegacyFile::parse` takes `&[LegacyInput<'_>]`.

## Key Upstream Features Landed

- **Quick Selection `#12925` & selection modes**: upstream `QuickSelectionMode`, `options_bar.rs`/`selection.rs`, `tool_feedback.rs`, `tool_reset.rs`, and empty-selection cursor/drag semantics.
- **Document & panel improvements**: Info panel document memory sizes (`ee6975637b`), Windows Print driver Properties button (`6706c23641`), Grayscale Curves PSD import/record 0 handling (`fa9583c73b`, `4f6e70963b`), RAW Develop incremental part caching (`0f39add8e6`, `17b91721b3`), Move tool/Free Transform selection preservation (`2108ab4529`, `574166b733`), Patch outside-click deselect (`9b831dff67`), and unreadable memory-limit handling (`7f995b85c4`).
- **Menu & scorecard status**: `672 of 672 menu items live (100.0%)`, `73` tools, `12 of 229` unread settings (`docs/scorecard.md`).

## Dual-Modified Kept Files (`38` in `photocraft`, `31` in `craft-libs`)

- **`photocraft` (`38`)**: `ATTRIBUTION.md`, `Cargo.lock`, `Cargo.toml`, `apps/photocraft/src/tablet.rs`, `crates/automation/src/server.rs`, `crates/engine-core/Cargo.toml`, `crates/engine-core/src/{cmd,lib}.rs`, `crates/engine-core/src/cmd/{float_cmds.rs,print_cmds/tests.rs}`, `crates/engine-core/src/prefs/{saved,tests}.rs`, `crates/engine-paint/src/cmd/retouch_cmds.rs`, `crates/engine/src/install/command_ids.txt`, `crates/ipp/Cargo.toml`, `crates/ui-egui/src/{app,canvas,lib,state}.rs`, `crates/ui-egui/src/app/framework.rs`, `crates/ui-egui/src/canvas/{canvas_tool_menu,cursor_policy,document_windows,tool_feedback}.rs`, `crates/ui-egui/src/canvas/tools/mod.rs`, `crates/ui-egui/src/dialogs/file_ui/print.rs`, `crates/ui-egui/src/panels/{layers_tree.rs,options_bar/selection.rs}`, `crates/ui-egui/src/prefs/prefs_ui/tests.rs`, `crates/ui-egui/src/state/tool_options.rs`, `crates/ui-egui/src/tools/{brush_cursor,tool_reset,type_tool}.rs`, `crates/ui-egui/src/tools/retouch_ui/{bar/select,tests}.rs`, `crates/ui-egui/src/tools/type_tool/host.rs`, `crates/ui-egui/src/updates_ui.rs`, `docs/contributing.md`.
- **`craft-libs` (`31`)**: `.github/workflows/workspace.yml`, `CHANGELOG.md`, `Cargo.lock`, `crates/automation/tests/it/{control,synthetic}.rs`, `crates/color-ui/src/ui/{gradient/editor/bar,picker/channel}.rs`, `crates/font-manager/src/{picker,picker/rank,picker/rows}.rs`, `crates/font-manager/tests/it/picker.rs`, `crates/mesh/src/obj.rs`, `crates/print/src/{lib,spool,windows}.rs`, `crates/ui-contract/src/primitives/mod.rs`, `crates/ui-contract/src/runtime/{egui/injected,egui/text_edit,focus/policy,keys,keys/input,keys/route,layout_memory,windows}.rs`, `crates/ui-contract/src/testing/key_trials.rs`, `crates/ui-contract/tests/it/runtime/{mod,windows}.rs`, `crates/ui-panels/src/rails/flyout.rs`, `crates/ui-widgets/src/{buttons/icon_button,pickers/select,text/word_run}.rs`.

## What Is Not Proven by These Runs

- Corpus tests run the pinned CI sample set (`photocraft_test_corpus`); an exhaustive `PHOTOCRAFT_FULL_SWEEP=1` sweep over every external corpus file was not executed.
- Interactive multi-minute GUI manual editing sessions beyond the `15s` desktop smoke launch (`WINDOW: PhotoCraft`) were not run manually.
