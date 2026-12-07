# Upstream Inventory & Dual-Modified File Audit (`v1.5.8` / `craft-libs v1.2.4`)

## Commit & Diff Counts

- **`craft-libs` (`e17f3cd10c..55ce4428be`, merge `8ef6511224`)**:
  - `500` total upstream commits (`292` non-merge)
  - `355 files changed, 41,823 insertions(+), 6,126 deletions(-)` (`p1..p2`); merge diff `288 files changed, 41,551 insertions(+), 1,982 deletions(-)`
- **`photocraft` (`5f38b7ea0d..921d1e6072`, merge `19757ed53d`)**:
  - `408` total upstream commits (`204` non-merge)
  - `456 files changed, 11,436 insertions(+), 151,257 deletions(-)` (`p1..p2`); merge diff `230 files changed, 11,126 insertions(+), 1,669 deletions(-)`

## Cross-Repo Pin & API Surface Check

- **`craft-libs` pins**: `44` root `Cargo.toml` entries + `2` member entries (`crates/engine-core/Cargo.toml`, `crates/ipp/Cargo.toml`) and `99` `Cargo.lock` package entries pinned to `ussoewwin/craft-libs` `086f04bd7fa25789f6d1a50c729b8c1e677e2b16`.
- **`egui` (`14` patches)** pinned to `6efc317490d9aaac118cd7a2bc9471b0a2eca96d` (`= craft::egui_fork::REV`); `winit` pinned to `3fd7ae64762f82a73b78bd24f453f82c4291067d`.
- **Upstream `craft-libs` CMS & ASR changes**:
  - `craft-libs/crates/cms/src/profile.rs:557` (`clut.use_trilinear();`), `craft-libs/crates/cms/tests/fogra39.rs:439` (`assert!(worst <= 2.5, "worst ink difference {worst} %");`)
  - Upstream public API additions across `craft-asr` (`audio.rs`, `candle_backend/{mel,mod}.rs`, `consent.rs`, `download.rs`, `manifest.rs`, `provider.rs`) and `craft-atomic` (`acl.rs`).

## Key Upstream Features Landed

- **`SelectionBrush` (`Tool::SelectionBrush`, `73` tools total)**: new painted selection brush engine command (`crates/engine-paint/src/cmd/selection_brush_cmds.rs`), options bar, soft tint preview overlay (`selection_brush_preview.rs`), keyboard `[`/`]`/`Escape` handling, and cursor badges (`#20339`, `#16848`).
- **Brushes & Retouch**: Color Dynamics opacity/mix layering (`#14289`), Dual Brush Hard Mix / Linear Height (`#17315`), Indexed/Bitmap lock-transparency and mode remaps (`#17604`), pencil/brush Shape Dynamics preservation (`#17626`), Opacity/Flow negative/zero alerts.
- **Panels, Crops & Menus**: Layers panel greyed filter bar inside crop mode (`#21144`), Layers menu Merge/Flatten & Rename ordering (`#17254`, `672 / 672` menu items live), Edit in Quick Mask check mark (`#17792`), Gradient live/Classic readouts & Shape Burst outside-stroke fallback, Magnetic Lasso/Brush idle Info hints, Artboard `content_rects` (`#19827`), Zoom canvas menu without Fill Screen (`#12069`).
- **Formats & I/O**: DICOM batch loading tests, Layer Comps per-document selection & scratch cleanup, Apply Image Grayscale/group channel filtering, action journal skipping `labelText` on `file.print`, dynamic `windows.data.pdf.dll` loading via `winprint`.

## Dual-Modified Kept Files (42 in `photocraft`, 9 in `craft-libs`)

- **`photocraft` (`42`)**: `ATTRIBUTION.md`, `Cargo.lock`, `Cargo.toml`, `README.md`, `crates/automation/src/server.rs`, `crates/engine-core/Cargo.toml`, `crates/engine-core/src/cmd/{float_cmds,print_cmds}.rs`, `crates/engine-core/src/{install,prefs,shell_commands}.rs`, `crates/engine/src/install/command_ids.txt`, `crates/engine/tests/it/main.rs`, `crates/io/src/lib.rs`, `crates/ipp/Cargo.toml`, `crates/ui-egui/src/{app,lib,state,tools}.rs`, `crates/ui-egui/src/canvas/{canvas_tool_menu,cursor_policy,paint_tool,tool_feedback}.rs`, `crates/ui-egui/src/canvas/tools/{mod,move_tool,selection}.rs`, `crates/ui-egui/src/dialogs/file_ui/print.rs`, `crates/ui-egui/src/input/hold_keys/tests.rs`, `crates/ui-egui/src/panels/{layers,layers_tree,options_bar,options_bar/selection,tool_commands,toolbar}.rs`, `crates/ui-egui/src/state/{tool,tool_options}.rs`, `crates/ui-egui/src/tools/{artboard_tool,retouch_ui,retouch_ui/bar/heal,tool_reset}.rs`, `crates/ui-egui/src/tools/type_tool/host.rs`, `docs/contributing.md`.
- **`craft-libs` (`9`)**: `CHANGELOG.md`, `Cargo.lock`, `crates/audio/src/track.rs`, `crates/ui-contract/src/primitives/mod.rs`, `crates/ui-contract/src/runtime/{egui/text_edit,layout_memory,windows}.rs`, `crates/ui-contract/tests/it/runtime/windows.rs`, `crates/ui-panels/src/rails/flyout.rs`.
