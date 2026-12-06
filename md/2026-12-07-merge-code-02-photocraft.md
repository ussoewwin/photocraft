# `photocraft` Upstream Sync (`914cf666d9..418946bfbb`, Release `v1.5.7`)

## Merge Summary

- Merge commit: `8c0b2de3f158` (parents `914cf666d9` fork, `418946bfbb` `upstream/main`)
- Upstream volume: `720` commits (`421` non-merge); merge diff `441 files changed, 28872 insertions(+), 1858 deletions(-)`
- `upstream/main` behind count at verified `HEAD` (`0c0b0729d1`): `0`
- Conflict files (`8`): `Cargo.lock`, `Cargo.toml`, `crates/engine-core/src/prefs/tests.rs`, `crates/ui-egui/src/canvas/document_windows.rs`, `crates/ui-egui/src/canvas/paint_tool.rs`, `crates/ui-egui/src/canvas/tools/move_tool.rs`, `crates/ui-egui/src/state/tool.rs`, `crates/ui-egui/src/tools/brush_cursor.rs`
- Dual-modified kept files: `39` files differing from both parents

## Pin Alignment

- Updated `Cargo.toml`, `crates/engine-core/Cargo.toml` (`craft-pcraft-tip`), `crates/ipp/Cargo.toml` (`craft-ipp`), and all `98` `Cargo.lock` entries to `ussoewwin/craft-libs` rev `8f00aad601dd848e5883c2f678378e855d749f1a`.
- Aligned `[patch.crates-io]` `egui*` to `f587623d46802985d60616a8fe0137913e8f16c9` (`= craft::egui_fork::REV`) and `winit` to `3fd7ae64762f82a73b78bd24f453f82c4291067d`.

## Post-Merge Repair Commits

1. `a2a2258892` — `chore(ui-egui): format brush_cursor`
2. `38a115ff2a` — `build: align member craft-libs pins to 8f00aad601`
3. `35731791ff` — `fix(ui-egui): wrap layer_transfer::armed in with_app closure`
4. `4e169547fc` — `Adapt ui-egui tests and overlays to updated craft-libs (#4275, #19827, #17660)`
   - Updated `tool_presets_row_icon_tests.rs` and `toolbar_quick_mask_icon_tests.rs` to compare `(TextureId, Rect /* uv */)` for shared icon atlas pages (`craft-libs` `#4275`).
   - Populated `ArtboardItem::content` via `collect_board_content`, handled `ArtboardEvent::HandOff { .. }`, and dragged board name labels in `artboard_smart_guides_tests.rs` (`craft-libs` `#19827`, `ArtboardRules::PHOTOSHOP.move_by_label = true`).
   - Extracted `layers_tree::blend_modes_list` and moved `LayerFilterBar` outside `LayersPanel::filter_bar(false)` in `layers.rs` so `crop_rows` and `layers()` share identical `LayersPanel::Stack` geometry on initial `Down` press (`crop_layers_panel_commit_tests` #17660).
5. `0c0b0729d1` — `fix(io): release PSD decode admission guard before text preparation`
   - Dropped `admission_guard` (`psd_gate`) after `psd_to_document_owned` finishes pixel decoding and before `text_import::prepare(&mut document, txt2.as_ref())` locks `photocraft_text::shared()`, eliminating the ABBA lock-order inversion between concurrent PSD imports holding `photocraft_text::shared()` and `psd_gate`.

## 6-Stage Validation & Cleanup (`0c0b0729d1`)

| Stage | Result | Duration |
|---|---|---|
| `photocraft_gates` | exit 0 | 673.56s |
| `photocraft_targeted_tests` | `4,361 passed (5 slow), 12 skipped` + `210 passed, 6,959 skipped` | 689.1s |
| `photocraft_workspace_tests` | `20,289 passed (5 slow), 0 failed, 102 skipped` | 2,060.27s |
| `photocraft_panic_hunt` | `8 passed, 0 failed` | 57.31s |
| `photocraft_test_corpus` | `1 + 35 + 1,326 + 1 + 229 + 782 + 700 passed, 0 failed` | 1,218.95s |
| `photocraft_build_release` | `photocraft.exe` + `photocraft-cli.exe` built & smoke verified (`4/4` backup) | 1,926.65s |
| `photocraft_cleanup` | `product guard: 4/4 equal`, `0 leftovers`, `D: +171.51 GB` freed | 90s |
