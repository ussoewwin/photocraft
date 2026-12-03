# 2026-12-03 v1.5.5 Round: Upstream Inventory & Kept Fork Files

## Upstream Sync Summary

- **`craft-libs` (`dbcdfc8354..e579081870` -> `4787447762`):** 9 commits (7 non-merge), 4 files changed (`+138 / -10`). Focused on `ui-contract` and `ui-panels` layout sizing/label placement fixes (`photocraft#18833`, `photocraft#18850`).
- **`photocraft` (`03fe6eab0..44f38f0aa` -> `df069eab65`):** 315 commits (198 non-merge), 300 files changed (`+15,069 / -765`).

### Selected Upstream Changes in `photocraft` (`03fe6eab0..44f38f0aa`)

- **Menu parity & UI controls:** `a208e03c7` ("Let View Show hide artboard names", bringing live menu parity from `665/665` to `666/666` and headless reach to `518 yes`), `be52fb47c` ("fix(ui): lend Rotate View command drags to Move"), `19b3886a1` (omit bit depth from Indexed Quick Mask titles `#19009`), `148ab641a` / `de1112fb5` (reset dismissed warning dialogs from General preferences).
- **Painting & retouching:** Block Eraser history/smoothing & size/hardness keys (`1ef2395f0`, `90089a661`, `cc054c57c`, `#17695`), Background Eraser target refusal & Shift-drag isolation (`2ad71f585`, `f520f3e4b`, `961a33f8b`, `891fce158`, `#18094`), Pencil 32-bit RGB/Grayscale hard tip & pressure overrides (`8f347b9d3`, `edfca5582`, `c2b831333`, `#17560`), Polygonal Lasso canvas clamping (`81e133650`, `80bc051a9`, `#18117`).
- **Color, I/O & Data Sets:** Working-space previews & sampling in Color Range/Replace Color (`7c645e526`, `5f5959051`, `dfc29bc25`, `a6359b1d7`, `7ff04a0c0`), `.tx` read-only tiled MIP-mapped TIFF support (`a75757eb3`, `a43c24746`, `41d5572c3`), Data Sets as Files missing-image prompt & safety guards (`5409efbd6`, `65e10fa0b`, `44c80e3f4`, `#13767`), PDF profile-embedding adherence (`0bcd52f1f`), Print Scale range `0.01%..1500%` (`0e446923e`, `#14135`).
- **Test/CI splitting:** `0b1b82e31` (Patch fill one Structure per test `#19377`), `494bbd8a2` (Windows nextest agent link isolation `#19378`).

## Dual-Modified Kept Files (`photocraft`, 30 files)

Every fork modification across these 30 files differs from both merge parents (`df069eab65^1` and `df069eab65^2`), retaining fork behavior atop upstream updates:

- `.config/nextest.toml`
- `Cargo.lock`
- `crates/engine-core/src/cmd/edit_cmds.rs`
- `crates/engine-core/src/cmd/layer_copy_cmds.rs`
- `crates/engine-core/src/cmd/mode_cmds/tests.rs`
- `crates/engine-core/src/lib.rs`
- `crates/engine-core/src/prefs.rs`
- `crates/engine-core/src/prefs/saved.rs`
- `crates/engine-paint/src/cmd/retouch_cmds.rs`
- `crates/engine/src/install/command_ids.txt`
- `crates/engine/tests/it/main.rs`
- `crates/io/tests/it/pattern_fill_psd.rs`
- `crates/ui-egui/src/app/framework.rs`
- `crates/ui-egui/src/canvas.rs`
- `crates/ui-egui/src/canvas/canvas_tool_menu.rs`
- `crates/ui-egui/src/canvas/paint_tool.rs`
- `crates/ui-egui/src/canvas/tools/mod.rs`
- `crates/ui-egui/src/canvas/tools/move_tool.rs`
- `crates/ui-egui/src/canvas/tools/selection.rs`
- `crates/ui-egui/src/dialogs/file_ui/print.rs`
- `crates/ui-egui/src/input/hold_keys/tests.rs`
- `crates/ui-egui/src/lib.rs`
- `crates/ui-egui/src/panels/options_bar.rs`
- `crates/ui-egui/src/panels/options_bar/selection.rs`
- `crates/ui-egui/src/panels/toolbar.rs`
- `crates/ui-egui/src/tools/retouch_ui.rs`
- `crates/ui-egui/src/tools/retouch_ui/tests.rs`
- `crates/ui-egui/src/tools/tool_reset.rs`
- `crates/ui-egui/src/tools/type_tool/host.rs`
- `xtask/src/main.rs`
