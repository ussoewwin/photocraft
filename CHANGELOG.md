## Version 1.7.8

- **Changed**: **upstream main is merged (`c48fd70863`, upstream `e3a4bb5436`, `1127 files changed, 81480 insertions(+), 6479 deletions(-)`), with `craft-libs` pinned at `d07d6f8530` (`v1.4.2`).** `egui` is `3825167ffcd80f99c1c72993f084d7cd86c50ba9`, `winit` stays `3825167ffcd80f99c1c72993f084d7cd86c50ba9`, and `craft-i18n` is `3cce58e1cf01573ef18ab2d80680fa1678045cbb`. Menu parity stands at `725 of 737 menu items live (98.4%)`. The upstream range `a1423ee5cd..e3a4bb5436` carries 2047 commits (1317 non-merge).
- **Merged**: **11 conflict(s) resolved (`Cargo.lock`, `Cargo.toml`, `crates/engine-core/Cargo.toml`, `crates/engine-core/src/cmd/float_cmds.rs`, `crates/ipp/Cargo.toml`, `crates/ui-egui/src/app.rs`, `crates/ui-egui/src/app/commands.rs`, `crates/ui-egui/src/canvas/tools/selection.rs`, `crates/ui-egui/src/dialogs/filter_dialog.rs`, `crates/ui-egui/src/lib.rs`, `crates/vector/src/edit.rs`), 61 kept files differing from both parents (`dropped_upstream = 0`, `lost_fork = 0`).**
- **Fixed**: `970c89ae43 chore(deps): sync craft-libs pins to d07d6f8530 and bump zbus to 5.19.1`; `f4b3b2fd0e fix(ui-egui): drop unused mut in commands.rs and extract reply_control_job helper in jobs_ui.rs`; `761cb3880d fix(ui-egui,engine-paint): resolve 7 workspace test failures after upstream merge and craft-libs pin bump`; `c84389eee2 docs(parity): refresh parity-checklist.md from cargo xtask parity`; `21a25b0517 style(ui-egui): format retouch_ui test and values.rs per rustfmt`; `560b1cd03f fix(ui-egui): send both axes on unkeepable clone source edit and reuse canceled target on Set`; `6eaeb8d6cc style(ui-egui): format values.rs begun fallback chain per rustfmt`; `506ed515e5 fix(ui-egui): clamp unkeepable clone source shown size so LinkedFields matches stored scale`.
- **Measured**: `photocraft_build_release` exit 0 (2529.65s); `photocraft_gates` exit 0 (818.21s); `photocraft_panic_hunt` exit 0 (169.63s); `photocraft_targeted_tests` exit 0 (670.7s); `photocraft_test_corpus` exit 0 (2190.27s); `photocraft_workspace_tests` exit 0 (3527.05s); `photocraft.exe` 405,473,280 B (`742381B05A5B14BCFF9D82A83C74EC793EED0635495B1EB576F5B32BC6AA0AF3`), `photocraft.pdb` 45,551,616 B (`BEDFA13A0EA44782F776C2C6A9C07708E075E4249694E4102E18DD2A5BF55661`), `photocraft-cli.exe` 180,545,024 B (`25A457BDD4D77E63E4AC0990C139CAEFF1F8B66A73A3B628670F7D1BAA16FCEB`), `photocraft_cli.pdb` 13,955,072 B (`49EA76C0DA2E4304967653652AAAA8D4CBCD0A70F49FE32ACDBCD10790D22F54`).
- See [Release Notes v1.7.8](https://github.com/ussoewwin/photocraft/releases/tag/v1.7.8) for details.

## Version 1.7.7

- **Changed**: **upstream main is merged (`4794b5d6ad`, upstream `a1423ee5cd`, `2433 files changed, 151603 insertions(+), 46694 deletions(-)`), with `craft-libs` pinned at `12413c88fc` (`v1.4.1`).** `egui` is `3825167ffcd80f99c1c72993f084d7cd86c50ba9`, `winit` stays `3825167ffcd80f99c1c72993f084d7cd86c50ba9`, and `craft-i18n` is `3cce58e1cf01573ef18ab2d80680fa1678045cbb`. Menu parity stands at `722 of 734 menu items live (98.4%)`. The upstream range `3f0f2be1e4..a1423ee5cd` carries 4731 commits (3020 non-merge).
- **Merged**: **18 conflict(s) resolved (`Cargo.lock`, `Cargo.toml`, `crates/algo/src/paint.rs`, `crates/algo/src/selection.rs`, `crates/engine-core/Cargo.toml`, `crates/engine-core/src/cmd/layer_copy_cmds.rs`, `crates/engine-core/src/cmd/selection_cmds.rs`, `crates/engine-core/src/cmd/table/core/select_menu.rs`, `crates/engine-paint/src/cmd/paint_cmds.rs`, `crates/ipp/Cargo.toml`, `crates/ui-egui/src/canvas/canvas_tool_menu.rs`, `crates/ui-egui/src/canvas/quick_selection_cursor_tests.rs`, `crates/ui-egui/src/canvas/tools/move_tool.rs`, `crates/ui-egui/src/menus/workspace_ui.rs`, `crates/ui-egui/src/panels/layer_transfer.rs`, `crates/ui-egui/src/panels/layer_transfer/tests.rs`, `crates/ui-egui/src/tools/brush_cursor.rs`, `crates/ui-egui/src/tools/move_box.rs`), 77 kept files differing from both parents (`dropped_upstream = 0`, `lost_fork = 0`).**
- **Fixed**: `ebfb0f8df9 chore: sync craft-libs pins to 12413c88fc`; `bb1d58ea1e style: rustfmt selection.rs, paint_cmds.rs, and brush_cursor.rs after merge`; `9a25d5dc34 fix(ui-egui): pass whole and zoom args to layer_transfer::begin and move_box::begin`; `b76571aeed fix(ui-egui): deselect setup fill rect in fork layer_transfer tests for upstream #27053`; `c8a9e7041a fix(vector): align curvature_knots with craft-libs kappa-curve (#12698)`; `55f6d8840e Follow craft-libs rounding, magnetic lasso snapping, and sampler pixel centre (#34459)`; `0fd398f87f Adapt 8 upstream test suites to newer craft-libs (#34459, craft-libs#10991)`.
- **Measured**: `photocraft_build_release` exit 0 (2425.69s); `photocraft_gates` exit 0 (1198.12s); `photocraft_panic_hunt` exit 0 (166.7s); `photocraft_targeted_tests` exit 0 (1062.44s); `photocraft_test_corpus` exit 0 (2054.83s); `photocraft_workspace_tests` exit 0 (3574.85s); `photocraft.exe` 397,663,744 B (`4E4DD0AAAB88501E87F2DD82A6C52B95483C8AC6CA2369D2D82C95E3F127AA07`), `photocraft.pdb` 44,183,552 B (`4ED53334B741FD6DCFB042C10BB2C1D25481D1A9F65359DE9FB74CC951961D5F`), `photocraft-cli.exe` 178,107,392 B (`51FCB567F06F165E672E7492F247574CD2F57A6239738D3D593130A9D5297BDA`), `photocraft_cli.pdb` 13,783,040 B (`DECB3F1D9D646F3B8DBFCEF25345C49822549B25ADB6C4B69E55E415EA521A45`).
- See [Release Notes v1.7.7](https://github.com/ussoewwin/photocraft/releases/tag/v1.7.7) for details.

## Version 1.7.6

- **Changed**: **upstream main is merged (`af2e68bfda`, upstream `3f0f2be1e4`, `1873 files changed, 144334 insertions(+), 11037 deletions(-)`), with `craft-libs` pinned at `d9ca93445f` (`v1.4.0`).** `egui` is `3825167ffcd80f99c1c72993f084d7cd86c50ba9`, `winit` stays `60d49bec0ab21a0f085dd0f89587771d42fdeda4`, and `craft-i18n` moves to `3cce58e1cf01573ef18ab2d80680fa1678045cbb`; all `48+2` manifest references (`Cargo.toml` 48, `crates/engine-core/Cargo.toml` 1, `crates/ipp/Cargo.toml` 1) and `121` `Cargo.lock` entries point at `d9ca93445ff6844c719db43a7ac32793132c30aa`. The upstream range `8514f6e448..3f0f2be1e4` carries 3,680 commits (2,441 non-merge). Menu parity stands at `714 of 718 menu items live (99.4%)`.
- **Merged**: **23 conflicts resolved (`ATTRIBUTION.md`, `Cargo.lock`, `Cargo.toml`, `crates/engine-core/Cargo.toml`, `crates/engine-core/src/cmd/layer_copy_cmds.rs`, `crates/engine-core/src/new_layer.rs`, `crates/engine-paint/src/cmd/paint_cmds.rs`, `crates/ipp/Cargo.toml`, `crates/ui-base/build.rs`, `crates/ui-base/src/i18n.rs`, `crates/ui-egui/build.rs`, `crates/ui-egui/src/canvas/tools/move_tool.rs`, `crates/ui-egui/src/menus/workspace_ui.rs`, `crates/ui-egui/src/panels/layer_transfer.rs`, `crates/ui-egui/src/panels/layer_transfer/tests.rs`, `crates/ui-egui/src/panels/layers_tree.rs`, `crates/ui-egui/src/panels/panel_docking.rs`, `crates/ui-egui/src/prefs/prefs_ui/dialogs.rs`, `crates/ui-egui/src/shape_stroke_width_alert_title_tests.rs`, `crates/ui-egui/src/tool_shift_cycle_order_tests.rs`, `crates/ui-egui/src/tools/brush_cursor.rs`, `crates/ui-egui/src/tools/move_box.rs`, `crates/ui-egui/tests/it/system_locale.rs`), 84 kept files differing from both parents (`dropped_upstream = 0`, `lost_fork = 0`).** Ported fork `i18n/fork/ja/{photocraft,common}.tsv` embedding into `crates/ui-base/build.rs`, retained `JAPANESE_FONT_SAMPLE` in `crates/ui-base/src/i18n.rs`, preserved both `ATTRIBUTION.md` entries, `aboveClipGroup` alongside `open_top_group` in `new_layer.rs`, `bucket_fill_inks_with_gap_closing` alongside `paint_gradient_inks` in `paint_cmds.rs`, `cut` / `cut_source` / `prior_src` alongside `by_place` / `used` in `layer_copy_cmds.rs`, and all 27 fork markers (`workspace_full_reset`, `LamaCleaner`, `Sam3Select`, `closeGaps`, `selection_result_summary`, `japanese_kana_sample`, `brush_picker_content_size`, `window_vid` / `note_document`).
- **Fixed**: **post-merge adaptation (`47698f5fa1`, `e40d26eb24`, `2859a59f48`, `7a2071e733`, `7a2a72dd40`, `1f77b3126c`, `dd350002b8`, `f66bbdc85a`).** `47698f5fa1` wraps the `land_copies` closure for `rustfmt`. `e40d26eb24` adapts `layer_transfer.rs` and `move_box.rs` to updated upstream signatures. `2859a59f48` restores the `Queryable` import in `system_locale.rs`. `7a2071e733` and `7a2a72dd40` extract `take_raise_request` and `handle_floating_close` from `extra_windows` in `document_windows.rs` to satisfy `clippy::cognitive_complexity` and `clippy::let_unit_value`. `1f77b3126c` refuses cross-document layer transfers from non-layered document modes such as Duotone. `dd350002b8` restores fork expectations for the plain-`W` `Sam3Select` cycle in `tool_shift_cycle_order_tests.rs` and the `ja-JP` `system_locale` check, and `f66bbdc85a` combines the upstream `with_system_tags` hook with the `ja-JP` `ui.menu.list` assertion in `system_locale.rs`.
- **Measured**: `photocraft_gates` exit 0 (`168.61s`, 9 steps); `photocraft_targeted_tests` **7,699 (1 slow, 12 skipped) + 3 (3,915 skipped) + 788 (14,879 skipped) passed / 0 failed** (`470.96s`); `photocraft_workspace_tests` **35,571 passed (1 slow, 2 flaky) / 102 skipped / 0 failed** (`3,722.70s`); `photocraft_panic_hunt` **8 passed / 0 failed** (`195.11s`); `photocraft_test_corpus` **4,076 passed / 31 ignored / 0 failed** (`2,123.63s`); `photocraft_build_release` (`29.94s` incremental after `3,097.93s` clean build) produced `photocraft.exe` 436,152,832 B (`7208E2E5CE554A67E50D01DAF289DA23CA67EA5694DC15A3DDABF739F5FC6AB3`), `photocraft.pdb` 28,831,744 B (`84ACB62C1580515A5C271AFC7FB1E194659050B0F7BD68644787FCD7D5B30BE3`), `photocraft-cli.exe` 173,972,992 B (`31E6D32DB1A553D248495296399B051E1BFC9F97D4403CA443A9F71F75E7D63F`), `photocraft_cli.pdb` 13,627,392 B (`B747D3B73B66265AC835DE045186527A75CD0C0AC21B24C44A8297D7187BCC1E`), CLI `photocraft-cli 0.24.6 (dev build, f66bbdc85)`, smoke `WINDOW: PhotoCraft`, MCP sync `tools=20` + 5/5 `fork_e2e` OK; `craft-libs v1.4.0` suites `157` / `9,131 + 179` / clippy exit 0 / `36,555` passed.
- See [Release Notes v1.7.6](https://github.com/ussoewwin/photocraft/releases/tag/v1.7.6) for details.

## Version 1.7.5

- **Changed**: **upstream main is merged (`2a9fc533f6`, upstream `8514f6e448`, `366 files changed, 20001 insertions(+), 1565 deletions(-)`), with `craft-libs` pinned at `4a1ac23d32` (`v1.3.9`).** `egui` is `3825167ffcd80f99c1c72993f084d7cd86c50ba9`, `winit` stays `60d49bec0ab21a0f085dd0f89587771d42fdeda4`; all `48+2` manifest references (including new `craft-haptics`) and `119` `Cargo.lock` entries point at `4a1ac23d323c102e9efe81c232b4e8bbc35f3ff9`. The upstream range `237c123b85..8514f6e448` carries 587 commits (386 non-merge). Menu parity stands at `712 of 716 menu items live (99.4%)`.
- **Merged**: **10 conflicts resolved (`Cargo.lock`, `Cargo.toml`, `crates/engine-core/Cargo.toml`, `crates/engine-core/src/cmd/layer_copy_cmds.rs`, `crates/ipp/Cargo.toml`, `crates/ui-egui/src/canvas/cursor_policy.rs`, `crates/ui-egui/src/canvas/document_windows.rs`, `crates/ui-egui/src/canvas/quick_selection_cursor_tests.rs`, `crates/ui-egui/src/menus/workspace_ui.rs`, `crates/ui-egui/src/tools/brush_cursor.rs`), 45 kept files differing from both parents.** Preserves all 27 fork markers (`cut` / `cut_source` / `prior_src` rollback + `BoardsBeside` artboard placement, `window_vid` + `note_document`, `workspace_full_reset` always-enabled `Reset` + upstream always-enabled `Delete`, `quick_selection_badge` single upstream implementation + `bar_badge` / `.badge(bar_badge)`, `LamaCleaner`, `Sam3Select`, `closeGaps`, `selection_result_summary`, `japanese_kana_sample`, `brush_picker_content_size`).
- **Fixed**: **post-merge adaptation (`6e7a8443e4`, `496d627fbd`, `6887049a81`, `4c59906f8c`, `669271e9cf`).** `6e7a8443e4` syncs all 50 manifest pins and 119 `Cargo.lock` entries to `craft-libs` `4a1ac23d32`; `496d627fbd` restores `use craft::keymap::Mods;` in `brush_cursor.rs`; `6887049a81` and `4c59906f8c` extract `parse_cut_flag` and `lift_selection_copy` from `copy_to_document` in `layer_copy_cmds.rs` to satisfy `clippy::cognitive_complexity` (`31/30`); `669271e9cf` adapts the fork-only `the_quick_selection_cursor_shows_its_mode_badge` expectations with nothing selected to upstream `#28278` (keeping all assertions and no `#[ignore]`).
- **Measured**: `photocraft_gates` exit 0 (`422.92s`, 9 steps); `photocraft_targeted_tests` **6,959 (1 slow, 12 skipped) + 3 (3,558 skipped) + 679 (13,060 skipped) passed / 0 failed** (`490.23s`); `photocraft_workspace_tests` **32,238 passed (1 slow, 1 flaky) / 102 skipped / 0 failed** (`3,933.03s`); `photocraft_panic_hunt` **8 passed / 0 failed** (`216.36s`); `photocraft_test_corpus` **3,838 passed / 31 ignored / 0 failed** (`1,042.36s`); `photocraft_build_release` (`2,470.63s`) produced `photocraft.exe` 419,122,688 B (`F52C3DFD4254ACED`), `photocraft.pdb` 27,938,816 B (`FFD0211AEF7BC6B3`), `photocraft-cli.exe` 169,526,272 B (`0BAF9CA773798395`), `photocraft_cli.pdb` 13,381,632 B (`13AB6217A0BC3432`), CLI `photocraft-cli 0.24.6 (dev build, 669271e9c)`, smoke EXITED: 0, MCP sync `tools=20` + 5/5 `fork_e2e` OK; `craft-libs v1.3.9` suites `115` / `8,611 + 179` / clippy exit 0 / `34,919` passed.
- See [Release Notes v1.7.5](https://github.com/ussoewwin/photocraft/releases/tag/v1.7.5) for details.

## Version 1.7.4

- **Added**: **`workspace_full_reset` fork feature (`05845a4149`) — always-enabled `Reset Workspace` and full UI environment reset.** Overrides `craft-libs` `workspace_states` in `crates/ui-egui/src/menus/workspace_ui.rs::states` so `Window > Workspace > Reset Workspace` (`workspace.reset`) stays enabled without requiring a prior workspace switch to populate `WorkspaceSet::edited` (while still honoring modal / perspective-crop menu gates), and updates `workspace_ui::run(..., WorkspaceCommands::Reset)` to reset the complete UI state: docking layout & floating panels (`run_workspace`), open dock flyout (`app.ui.flyout`), command palette (`app.ui.palette.open`), `options_bar`, `status_bar`, `context_task_bar`, `task_bar` placement/tracking (`TaskBarPlace::default()` / `TaskBarTrack::default()`), floating options-bar place (`OptionsBarPlace::default()`), screen mode (`ScreenMode::Standard`), Tab/Shift+Tab hidden chrome (`ChromeToggle::ShowPanels`), captured workspace extras, and preference persistence (`dock::persist` + `dock::persist_task_bar`) while preserving host-owned `menu_bar`.
- **Changed**: **built directly on top of `v1.7.3` (`579a14f1c7`, upstream `8035f0c492`, `craft-libs` `620122c825` `v1.3.8`, `egui` `3825167ffcd8`, `winit` `60d49bec0ab2`).** No `craft-libs` source edits were needed; all 26 fork markers remain satisfied.
- **Documented**: recorded `workspace_full_reset` behavior and invariants in [`md/README.md`](md/README.md).
- **Measured**: at `05845a4149`: `photocraft_gates` exit 0 (9 steps: `fmt`, `clippy`, `xtask layers`, `panel-commands`, `parity`, `wasm`); `cargo fmt --check`, `cargo clippy -p photocraft-ui-egui --all-targets -- -D warnings`, and `photocraft-ui-egui` targeted tests (`test(workspace) or test(reset_workspace) or test(options_bar_float) or test(perspective_crop_menu_states)`) **117 passed / 0 failed**; release builds produced `photocraft.exe` 414,336,000 B (`34A1C46EBDEA753B`), `photocraft.pdb` 27,668,480 B (`0242FBC57D25274C`), `photocraft-cli.exe` 167,890,432 B (`71D88EDDB54CB820`), `photocraft_cli.pdb` 13,258,752 B (`C99F12F5F42CC802`), CLI `photocraft-cli 0.24.6 (dev build, 05845a414)`, 4/4 backup SHA-256 verified, and `photocraft_sync_mcp` `tools=20` + 5/5 `fork_e2e` OK (full workspace suite / panic hunt / test corpus were not re-run after `v1.7.3` `24eb6281be` for this scoped UI release).
- See [Release Notes v1.7.4](https://github.com/ussoewwin/photocraft/releases/tag/v1.7.4) for details.

## Version 1.7.3

- **Changed**: **upstream main is merged (`579a14f1c7`, upstream `8035f0c492`, `476 files changed, 28337 insertions(+), 2612 deletions(-)`), with `craft-libs` pinned at `620122c825` (`v1.3.8`).** `egui` is `3825167ffcd80f99c1c72993f084d7cd86c50ba9`, `winit` stays `60d49bec0ab21a0f085dd0f89587771d42fdeda4`; all `47+2` manifest references and `116` `Cargo.lock` entries point at `620122c825caf491407910088f36788f3bcafadf`. The upstream range `5f819d12fd..8035f0c492` carries 640 commits (444 non-merge). Menu parity stands at `711 of 715 menu items live (99.4%)`.
- **Merged**: **8 conflicts resolved (`Cargo.lock`, `Cargo.toml`, `crates/engine-core/Cargo.toml`, `crates/engine-core/src/cmd/layer_copy_cmds.rs`, `crates/ipp/Cargo.toml`, `crates/ui-egui/src/canvas/tools/move_tool.rs`, `crates/ui-egui/src/menus/view_cmds/arrange.rs`, `crates/ui-egui/src/panels/tool_commands.rs`), 47 kept files differing from both parents.** Preserves all 26 fork markers (`cut` / `cut_source` / `prior_src` rollback, `locked_layer` / `record_refused_press` / `may_transfer`, `TileAllVertically | TileAllHorizontally` pane splitting, `LamaCleaner`, `Sam3Select`, `closeGaps`, `selection_result_summary`, `japanese_kana_sample`, `brush_picker_content_size`).
- **Fixed**: **post-merge adaptation (`59d891efb0`, `3c82814ef2`, `9720fd9520`, `62ef402ed5`, `df57e07e79`, `24eb6281be`).** `59d891efb0` syncs all 49 manifest pins and `Cargo.lock` to `craft-libs` `620122c825`; `3c82814ef2` aligns `LamaCleaner` default shortcut with the upstream 4-tool `B` group (`PR #21295`: `None` / `'\0'` in `shell_commands.rs`, `tool_commands.rs`, `state/tool.rs`, restores `shortcut_capture_tests.rs`, removes obsolete `BRUSH` / `shift_b_follows_the_reference_sequence` in `toolbar_group_order_tests.rs` while keeping `every_selectable_tool_has_a_toolbar_slot`); `9720fd9520` and `62ef402ed5` restore `agents_tests.rs` and `agent_panel_tests.rs` to upstream `InlineJobs` for async `AgentLink::sync` (and ignore `/反省文/` in `.gitignore`); `df57e07e79` restores `prefs_ui/tests.rs` `theme_star_saves_favorite_and_menu_groups_it` to query the hovered row's `"Add to Favorites"` button; `24eb6281be` restores `canvas/testing.rs` `double_click` to emit two single clicks (`storytold/craft-libs#10849`).
- **Measured**: `photocraft_gates` exit 0 (`466.26s`, 9 steps); `photocraft_targeted_tests` **6,815 (1 slow, 12 skipped) + 3 (3,534 skipped) + 635 (12,845 skipped) passed / 0 failed** (`630.69s`); `photocraft_workspace_tests` **31,741 passed (1 flaky) / 102 skipped / 0 failed** (`2,812.8s`); `photocraft_panic_hunt` **8 passed / 0 failed** (`115.01s`); `photocraft_test_corpus` **3,788 passed / 31 ignored / 0 failed** (`1,751.5s`); `photocraft_build_release` (`2,529.18s`) produced `photocraft.exe` 414,713,344 B (`0D81D41E849A9C1C`), `photocraft.pdb` 27,684,864 B (`D854C1250FFB5FA1`), `photocraft-cli.exe` 167,890,432 B (`876303BD0A451F6C`), `photocraft_cli.pdb` 13,258,752 B (`FFEDE7D24640281D`), CLI `photocraft-cli 0.24.6 (dev build, 24eb6281b)`, smoke EXITED: 0, MCP sync `tools=20` + 5/5 `fork_e2e` OK; `craft-libs v1.3.8` suites `115` / `8,388 + 179` / clippy exit 0 / `34,384` passed.
- See [Release Notes v1.7.3](https://github.com/ussoewwin/photocraft/releases/tag/v1.7.3) for details.

## Version 1.7.2

- **Changed**: **upstream main is merged (`0134e4b25d`, upstream `8884ac8b5b`, `648 files changed, 31259 insertions(+), 11022 deletions(-)`), with `craft-libs` pinned at `2488e26438` (`v1.3.7`).** `egui` is `600b52a40c0198f45567e3768eb359182aae7675`, `winit` stays `60d49bec0ab21a0f085dd0f89587771d42fdeda4`; all `47+2` manifest references and `115` `Cargo.lock` entries point at `2488e26438`. The upstream range `e3f439eeda..8884ac8b5b` carries 1,055 commits (644 non-merge).
- **Merged**: **19 conflicts resolved (`Cargo.lock`, `Cargo.toml`, `crates/engine-core/Cargo.toml`, `crates/ipp/Cargo.toml`, `crates/ui-egui/src/app/framework.rs`, `crates/ui-egui/src/canvas/canvas_tool_menu/pen_dialogs.rs`, `crates/ui-egui/src/canvas/tile_overlay.rs`, `crates/ui-egui/src/control/tests.rs`, `crates/ui-egui/src/i18n.rs`, `crates/ui-egui/src/menus/appearance_menu_trials.rs`, `crates/ui-egui/src/menus/invoke.rs`, `crates/ui-egui/src/menus/tests.rs`, `crates/ui-egui/src/prefs/prefs_ui/appearance.rs`, `crates/ui-egui/src/prefs/prefs_ui/custom_rows.rs`, `crates/ui-egui/src/prefs/prefs_ui/presentation_labels_tests.rs`, `crates/ui-egui/src/prefs/prefs_ui/tests.rs`, `crates/ui-egui/src/theme.rs`, `docs/parity-checklist.md`, `docs/scorecard.md`), 50 kept files differing from both parents.** Preserves all 26 fork markers (`JAPANESE_FONT_SAMPLE`, `LamaCleaner`, `Sam3Select`, `closeGaps`, `cut` / `cut_source` / `prior_src` rollback, `brush_picker_content_size`, etc.) while adopting upstream's `Scope::Suite` / `appearance_view()` / `ModalBackdrop::Clear` / `CatalogLayout` / `"Shape 1"` `select_on_focus()` updates.
- **Fixed**: **post-merge adaptation (`fca7c1d02a`, `74a2e7711f`, `0655a83089`).** `fca7c1d02a` restores `uncovered_script_faces()` in `theme.rs` for non-craft scripts (fixing `a_script_no_craft_face_draws_has_a_face_on_the_first_pass`) and configures the chip `BrushPresetPicker` with `.start_size(egui::vec2(384.0, 480.0))` (so initial openings align to the chip start with content fit and resize headroom while reopens center after resize); `74a2e7711f` updates pins and `Cargo.lock` to `craft-libs` `2488e26438c9`; `0655a83089` refreshes `docs/parity-checklist.md` from `cargo xtask parity`.
- **Measured**: `photocraft_gates` exit 0 (`2,279.66s`, 9 steps); `photocraft_targeted_tests` **6,656 (12 skipped) + 3 (3,445 skipped) + 595 (12,376 skipped) passed / 0 failed** (`2,455.37s`); `photocraft_workspace_tests` **30,783 passed (1 slow, 1 flaky) / 102 skipped / 0 failed** (`5,713.92s`); `photocraft_panic_hunt` **8 passed / 0 failed** (`350.73s`); `photocraft_test_corpus` **3,712 passed / 31 ignored** (`2,103.81s`); `photocraft_build_release` (`2,497.44s`) produced `photocraft.exe` 407,055,872 B (`DAB77619BCBE6206`), `photocraft.pdb` 27,086,848 B (`8C7217541B5EB735`), `photocraft-cli.exe` 165,499,392 B (`73068561934B6FC4`), `photocraft_cli.pdb` 13,185,024 B (`97D63D91FAC926C1`), CLI `photocraft-cli 0.24.6 (dev build, 0655a8308)`, smoke EXITED: 0, MCP sync `tools=20` + 5/5 `fork_e2e` OK; craft-libs `v1.3.7` suites `114` / `7,936 + 178` / clippy exit 0 / `33,373` passed.
- See [Release Notes v1.7.2](https://github.com/ussoewwin/photocraft/releases/tag/v1.7.2) for details.

## Version 1.7.1

- **Changed**: **upstream main is merged (`f2cc8be634`, upstream `358366205d`, `540 files changed, 28479 insertions(+), 3513 deletions(-)`), with `craft-libs` pinned at `87000f695df2` (`v1.3.6`).** `egui` is `600b52a40c0198f45567e3768eb359182aae7675`, `winit` stays `60d49bec0ab21a0f085dd0f89587771d42fdeda4`; all `47+2` manifest references and `112` `Cargo.lock` entries point at `87000f695df2`. The upstream range `9ee205c4b2..358366205d` carries 680 commits (381 non-merge).
- **Merged**: **3 conflicts resolved (`Cargo.lock`, `crates/ui-egui/src/conditional_mode_change_controls_tests.rs`, `crates/ui-egui/src/prefs/prefs_ui/tests.rs`), 52 kept files differing from both parents.** The fork's prefs test adaptations to the fork craft-libs (`ThemeChoice::Mode`, `AppearanceGroup` `Mode`, `suite().shown(&scope)`), the brush picker chip popup content fit and the `japanese_kana_sample` marker stay intact.
- **Fixed**: **post-merge adaptation (`a98c027113`, `fdab421953`, `9ad6703162`, `49d313c239`, `8aa943225e`).** `a98c027113` re-syncs the lockfile to `87000f695df2`; `fdab421953` restores the fork's prefs tests for the fork craft-libs and adds the upstream #25953 renames (`UI Language`, `UI Font Size`, `UI Scaling`) and the `workspace_tooltips_tests` module; `9ad6703162` reads the Presentation labels below their heading (the craft-libs `AppearanceGroup` also draws a `UI Font Size` row); `49d313c239` rustfmt; `8aa943225e` sets the chip picker anchor test to the content-fit height (378.5 x 863; the upstream #25074 fixed 280 x 360 `centered_size(CHIP_POPUP_SIZE)` opening is removed, restoring the pre-#25074 content fit).
- **Measured**: `photocraft_gates` exit 0 (`353.53s`, 9 steps); `photocraft_targeted_tests` **6,483 (10 slow, 12 skipped) + 3 + 567 passed / 0 failed** (`805.11s`); `photocraft_workspace_tests` **30,179 passed (11 slow) / 103 skipped / 0 failed** (`3,507.94s`); `photocraft_panic_hunt` **8 passed / 0 failed** (`130.61s`); `photocraft_test_corpus` **3,696 passed / 31 ignored** (`1,918.18s`); `photocraft_build_release` (`5,136.41s`) produced `photocraft.exe` 472,605,184 B (`0FC6D01C57345200`), `photocraft.pdb` 34,304,000 B (`C4208C2C49A9C96F`), `photocraft-cli.exe` 163,709,440 B (`64FDED04C9C1627F`), `photocraft_cli.pdb` 13,103,104 B (`75F6900890F794E1`), CLI `photocraft-cli 0.24.6 (dev build, 8aa943225)`, smoke `WINDOW: PhotoCraft`; craft-libs `v1.3.6` suites `113` / `7,753 + 174` / clippy exit 0 / `32,939` passed.
- See [Release Notes v1.7.1](https://github.com/ussoewwin/photocraft/releases/tag/v1.7.1) for details.

## Version 1.7.0

- **Changed**: **upstream main is merged (`fc115fd3f8`, upstream `3257bf2425`, `778 files changed, 44237 insertions(+), 8743 deletions(-)`), with `craft-libs` pinned at `fd5a6023af` (`v1.3.5`).** `egui` is `327a96f97134fe6b677b902a02534d4583043c4c`, `winit` stays `60d49bec0ab21a0f085dd0f89587771d42fdeda4`; all `47+2` manifest references and `112` `Cargo.lock` entries point at `fd5a6023af`. The upstream range `faff58fc1d..3257bf2425` carries 1,325 commits (794 non-merge).
- **Merged**: **15 conflicts resolved (`Cargo.lock`, `Cargo.toml`, `README.md`, `crates/engine-core/Cargo.toml`, `crates/engine-core/src/cmd/layer_copy_cmds.rs`, `crates/engine-paint/src/cmd/paint_cmds.rs`, `crates/ipp/Cargo.toml`, `crates/ui-egui/src/canvas/tools/mod.rs`, `crates/ui-egui/src/dialogs/file_ui/custom_paper_tests.rs`, `crates/ui-egui/src/dialogs/layer_style.rs`, `crates/ui-egui/src/i18n.rs`, `crates/ui-egui/src/panels/layers.rs`, `crates/ui-egui/src/panels/panel_docking.rs`, `crates/ui-egui/src/state.rs`, `crates/ui-egui/src/state/tool.rs`), 66 kept files differing from both parents.** The fork's `cut` / `cut_source` / `prior_src` snapshot rollback in `layer.copyToDocument`, `closeGaps` in `paint.bucket`, the `LamaCleaner` and `Sam3Select` tools, `JAPANESE_FONT_SAMPLE`, the fork `README.md` (own logo, 74 tools), the Blend mode Select minimum width and the hidden-layer deselect call stay intact.
- **Fixed**: **post-merge adaptation (`fdb08e94cb`, `17762a4833`, `0dad2e5d5d`, `0a120773b2`, `bcc879b2e4`, `1424b66bec`).** `fdb08e94cb` re-syncs the 49 pins and `Cargo.lock` to craft-libs `fd5a6023af`; `17762a4833` adapts the fork to the merged craft-libs theme APIs (`AccentIndicator` / `AccentFill` / `TextOnAccentFill` token renames, `histogram_bg` from `text.muted`, `text.on_picture`, `ThemeChoice::Mode(ModeChoice::…)`, `ThemeMenu::of(&themes, &shown)`, `AppearanceGroup` replacing the removed `AppearancePage`, scoped `SuiteClient` with `photocraft_scope()`, and the test call-sites); `0dad2e5d5d` regenerates `docs/parity-checklist.md` (707 of 709) and `docs/scorecard.md`; `0a120773b2`, `bcc879b2e4` and `1424b66bec` follow the new `AppearanceGroup` and `ThemeMenu` in the prefs and menus tests.
- **Measured**: `photocraft_gates` exit 0 (`745.51s`, 9 steps); `photocraft_targeted_tests` **6,335 (11 slow, 12 skipped) + 3 + 535 passed / 0 failed** (`1,001.51s`); `photocraft_workspace_tests` **29,612 passed (11 slow, 1 flaky) / 102 skipped / 0 failed** (`5,475.92s`); `photocraft_panic_hunt` **8 passed / 0 failed** (`229.26s`); `photocraft_test_corpus` **3,686 passed / 31 ignored** (`2,509.71s`); `photocraft_build_release` (`3,891.76s`) produced `photocraft.exe` 390,793,216 B (`6E04A3E5AA69E7B1`), `photocraft-cli.exe` 163,530,240 B (`00EDCF11F383D829`), `photocraft.pdb` 26,218,496 B (`6CEDD6C9A1868600`), `photocraft_cli.pdb` 13,111,296 B (`0B16EBFA9D9D8CB6`); CLI `photocraft-cli 0.24.6 (dev build, 1424b66be)`, smoke `WINDOW: PhotoCraft`.
- See [Release Notes v1.7.0](https://github.com/ussoewwin/photocraft/releases/tag/v1.7.0) for details.

## Version 1.6.9

- **Changed**: **upstream main is merged in three steps - `e1b3598b94` (upstream `70bc214c87`), `4145cc0f1f` (upstream `1eff3e323a`) and `b88b7a7ad5` (upstream `faff58fc1d`, `114 files changed, 5,768 insertions(+), 280 deletions(-)`), with `craft-libs` pinned at `071b52331bf9` (`v1.3.4`).** `egui` is `2bb73d8a200c75634e547460124e6ed1b280547f`, `winit` stays `60d49bec0ab21a0f085dd0f89587771d42fdeda4`; all `47+2` manifest references and `111` `Cargo.lock` entries point at `071b52331bf9` (the fork's Korean font-name rule `d9671b1eb8`, portable-path fix `b59b6ad4b4` and gradient overlay `parts.rs` port `071b52331b`).
- **Merged**: **1 conflict resolved (`crates/ui-egui/src/panels/panel_docking.rs`, 16 kept files differing from both parents).** Took upstream `faff58fc1d`'s file (`toolbar_wrapped` / `fit_toolbar` wrapped-toolbar grid, `ColumnArrow` import) and re-applied the fork's Blend mode Select minimum width (`blend_min = cx.text_width(TypeRole::Body, tl!("Normal")) + select_chrome`, no `tokens.size.length.short` floor); the CRLF blob that made the conflict whole-file is gone (stored LF).
- **Fixed**: **post-merge adaptation (`e85090c069`, `d19f9fdf80`, `67db5dc7fa`, `5cf250aaea`, `975076e01a`, `6eec87cec4`).** `d19f9fdf80` routes the Preferences dialog's `auto` draft language through `crate::i18n::system_lang()` (the notifications page tests no longer depend on the developer's locale); `67db5dc7fa`/`975076e01a`/`6eec87cec4` keep the app's `select.rect` reply in the upstream shape (`app_reply` maps a non-`noPixels` summary back to `null`; the engine Session keeps the measured selection summary); `e85090c069`/`5cf250aaea` pin craft-libs at `071b52331bf9` (upstream `639396c9`'s gradient overlay `parts.rs` change).
- **Measured**: `photocraft_gates` exit 0 (`1,813.96s`); `photocraft_targeted_tests` **6,179 (10 slow, 12 skipped) + 3 + 490 passed / 0 failed** (`2,024.25s`); `photocraft_workspace_tests` **28,808 passed (10 slow, 1 flaky) / 101 skipped / 0 failed** (`4,369.24s`); `photocraft_panic_hunt` **8 passed / 0 failed** (`136.10s`); `photocraft_test_corpus` **795 passed / 11 ignored** (`1,604.93s`); `photocraft_build_release` (`3,740.29s`) produced `photocraft.exe` 382,438,400 B (`7AD7F48730DDE438`), `photocraft.pdb` 25,907,200 B (`45A09B7B3C7CC870`), `photocraft-cli.exe` 162,051,584 B (`19727201D4A0147F`), `photocraft_cli.pdb` 13,086,720 B (`D5A62569A69E19BD`), CLI `0.24.6 (dev build, 6eec87cec)`, MCP sync `tools=20` + fork_e2e OK; `craft-libs v1.3.4` suites **103 / 7,257 + 172 / clippy exit 0 / 31,474 passed (83 skipped)**.
- See [Release Notes v1.6.9](https://github.com/ussoewwin/photocraft/releases/tag/v1.6.9) for details.

## Version 1.6.8

- **Changed**: **upstream main (`69625b6dc5..df871efe62`) is merged at behind 0 (`92517cb84b`), with `craft-libs` (`afab6167eb..ba31c631cc`) pinned at `b095a51cf3` (`v1.3.3`).** `2,881` upstream photocraft commits (`1,393` non-merge; `1,167` files, `+83,630 / -8,437`) and `489` upstream craft-libs commits (`300` non-merge; `412` files, `+22,864 / -2,197`) arrive, updating `ArrangeSpace<ViewKey>` / `ViewKey` view addressing, `new_layer` `enabled` / `mode_refusal`, `selection` `select_and_mask` (`#18178`), `LINE_WEIGHT_RANGE = 0.0..=1000.0` (PR #3023), shared `Mods::to_egui` modifier folding, `cursors` search (`#19430`), `egui` to `2bb73d8a200c75634e547460124e6ed1b280547f`, and `craft-i18n` to `e56d26244b`, while keeping `winit` at `60d49bec0ab21a0f085dd0f89587771d42fdeda4`. All `47+2` manifest references and `111` `Cargo.lock` entries move to `b095a51cf3d53ca53e1b82df53779aa5b6e87538`.
- **Merged**: **12 conflicts resolved across manifests and code (`92517cb84b`, 77 kept files differing from both parents).** Preserved fork `cut` / `cut_source` / `prior_src` snapshot rollback inside upstream's async `land_copies` pipeline (`layer_copy_cmds.rs`), `NewLayerPosition::AboveClipGroup` (`new_layer.rs`, `layer_menu.rs`), `window_vid` cleanup inside `document_windows.rs`, `JAPANESE_FONT_SAMPLE` alongside `settingsPage.integrations` (`i18n.rs`), `pub(crate)` visibility on `select_and_mask` (`panels/options_bar/selection.rs`), and both upstream and fork `layer_transfer` tests (`layer_transfer/tests.rs`), while adopting upstream `try_new_with_format_threads_on_backend` (`gpu/tests/it/pipelines.rs`).
- **Fixed**: **post-merge adaptation (`fcac9d55e1`, `0d1c6a6744`, `5d50078725`, `fa6763c98c`, `77905384c2`, `172906de42`, `c38a9a42f1`).** Finalized `new_layer` `enabled` / `mode_refusal` merge resolution (`0d1c6a6744`), aligned `TileAllVertically | TileAllHorizontally` `windows.consolidate` (`front_key`) and `over_tab` (`ViewKey::first`) with `ViewKey` (`5d50078725`), regenerated `docs/scorecard.md` and `docs/parity-checklist.md` (`672 of 672 menu items live`), pinned `"interface.language": "en"` in `cursors_search_tests` (`172906de42`), and aligned `shape_stroke_width_alert_title_tests` (`"Weight"` `"-1"` below `LINE_WEIGHT_RANGE` `0.0..=1000.0`), `selection_alt_right_click_tests` (`(Tool::EllipseMarquee, Modifiers::ALT | Modifiers::SHIFT)`), and `localized_font_order_tests` (covering both non-Japanese toggleable `"fr"` and fork-localized `"ja"`) (`c38a9a42f1`).
- **Measured**: `photocraft_gates` exit 0 (`988.53s`); `photocraft_targeted_tests` **5,620 (6 slow, 12 skipped) + 375 + 3 passed / 0 failed** (`1,143.66s`); `photocraft_workspace_tests` **26,201 passed (6 slow) / 101 skipped / 0 failed** (`3,538.03s`); `photocraft_panic_hunt` **8 passed / 0 failed** (`130.95s`); `photocraft_test_corpus` **3,422 passed / 0 failed** (`1,820.84s`); `photocraft_build_release` (`2,226.44s`) produced `photocraft.exe` 369,977,856 B (`5A69B58485449317`) and `photocraft-cli.exe` 154,399,232 B (`8097ED3300953107`), CLI `0.24.6 (dev build, c38a9a42f)`, smoke `EXITED: 0`, MCP sync `handshake=True, fork_e2e=True, tools=20`; `craft-libs v1.3.3` suites **103 / 6,884 + 162 / clippy exit 0 / 30,249 passed**.
- See [Release Notes v1.6.8](https://github.com/ussoewwin/photocraft/releases/tag/v1.6.8) for details.

## Version 1.6.6

- **Changed**: **upstream main (`d5623f1339..69625b6dc5`) is merged at behind 0 (`d8b42a086e`), with `craft-libs` (`048ccbe35b..afab6167eb`) pinned at `7f0b3306fb` (`v1.3.1`).** `1,737` upstream photocraft commits (`1,095` non-merge; `712` files, `+49,047 / -3,439`) and `389` upstream craft-libs commits (`264` non-merge; `288` files, `+19,663 / -1,467`) arrive, adding `craft-ps`, `.tbr` toolbar presets (`#14624`), `WindowLevel::Palette` floating document windows (`#10893`), `SendError::{Retry, Unconfirmed}` / `prepare_open` single-instance handoff, `require_directory_flush` atomic durability reporting, per-document Layers filters (`#11554`), and Preferences › Export layout (`#13783`). All `47+2` manifest references and `109` `Cargo.lock` entries move to `7f0b3306fb3cc14b74819aeee89247a341d8b837`, `egui` stays at `dab3e05b3ee4636814834c5d846e12ebcf133dc6`, and `winit` stays at `60d49bec0ab21a0f085dd0f89587771d42fdeda4`.
- **Merged**: **9 conflicts resolved across manifests and code (`d8b42a086e`, 52 kept files differing from both parents).** `apps/photocraft/src/single_instance.rs` maps `ConnectionRefused` to `SendError::Retry(REFUSED.to_string())` and prunes stale `instance.json` beside upstream's `SendError` / `prepare_open`; `crates/format/src/atomic.rs` takes upstream's `require_directory_flush` durability branch while keeping `ERROR_ACCESS_DENIED` handling in `dir_sync_unsupported`; `crates/ui-egui/src/canvas/document_windows.rs` preserves `window_vid` tracking inside upstream's `WindowLevel::Palette` window; `adjust_editors/ui_tests.rs` and `export_dialog/tests.rs` take upstream's updated test cases.
- **Fixed**: **post-merge adaptation (`2990c89014`, `f5ad671557`, `ae2164caac`).** `2990c89014` consumes the `Result` from `layer_filter_ui::deselect_hidden(app, &before)` in `crates/ui-egui/src/panels/layers.rs:113`; `f5ad671557` registers `("Sam3Select", b"sam3")` and `("LamaCleaner", b"lama")` in `TOOL_KEYS` (`crates/engine-core/src/prefs/toolbar_presets.rs`); `ae2164caac` pins `interface.language` to `"en"` inside `export_page_tests::harness` (`crates/ui-egui/src/prefs/prefs_ui/export_page_tests.rs`).
- **Measured**: `photocraft_gates` exit 0 (`1,000.31s`); `photocraft_targeted_tests` **5,169 (12 skipped) + 341 (9,202 skipped) passed / 0 failed** (`971.54s`); `photocraft_workspace_tests` **24,416 passed (6 slow, 2 flaky) / 99 skipped / 0 failed** (`3,971.99s`); `photocraft_panic_hunt` **8 passed / 0 failed** (`70.85s`); `photocraft_test_corpus` **3,305 passed / 0 failed** (`1,748.29s`); `photocraft_build_release` (`2,362.72s`) produced `photocraft.exe` 354,392,064 B (`18DA697ED189DDA0`) and `photocraft-cli.exe` 150,609,920 B (`29C85DADAC5E5625`), CLI `0.24.6 (dev build, ae2164caa)`, smoke `EXITED: 0`; `craft-libs v1.3.1` suites **103 / 6,634 + 162 / clippy exit 0 / 29,833 passed**.
- See [Release Notes v1.6.6](https://github.com/ussoewwin/photocraft/releases/tag/v1.6.6) for details.

## Version 1.6.5

- **Changed**: **upstream main (`6f2c920b2f..f58d30c047`) is merged at behind 0 (`cf7cec2280`), with `craft-libs` (`bb100acc47..048ccbe35b`) pinned at `3cbe523bb3` (`v1.3.0`).** `371` upstream photocraft commits (`267` files, `+17,132 / -1,153`) and `457` upstream craft-libs commits (`515` files, `+20,869 / -2,235`) arrive. All `46+2` manifest references and `Cargo.lock` entries move to `3cbe523bb3dcc7461b4e6f5104c64636d7d0c568`, `egui` to `dab3e05b3ee4636814834c5d846e12ebcf133dc6`, `winit` stays at `60d49bec0ab21a0f085dd0f89587771d42fdeda4`, and `zip` updates `9.5.1 -> 9.9.0`.
- **Merged**: **6 conflicts resolved across manifests and code (`cf7cec2280`, 24 kept files differing from both parents).** `crates/ui-egui/src/canvas/tools/move_tool.rs` keeps fork `locked_layer` / `locked_hit_at` / `may_transfer` / `record_refused_press` / `Kind::Refused` prompt guard beside upstream `inside_document` and `Kind::Background(target)` conversion flow; `crates/ui-egui/src/menus/view_cmds/arrange.rs` keeps fork `TileAllVertically | TileAllHorizontally` pane splitting beside upstream `FloatInWindow` / `NewWindowForDocument` `initial_size` and `FloatAllInWindows` `place_windows`.
- **Fixed**: **post-merge adaptation (`be41496bbd`, `92f5bdc2b4`).** `be41496bbd` calls `record_refused_press(app, p)` before the `Kind::Background(target)` return in `move_tool.rs`, guards `move_background_prompt::open` with `!layer_transfer::armed(app)`, and updates `same_document_blocked_move_with_multiple_documents_shows_lock_message` to lock the painted layer (`layer.lockLayers`). `92f5bdc2b4` adapts four `ui-egui` test files (`layer_style/tests.rs`, `file_info_categories_tests.rs`, `export_dialog/tests.rs`, `adjust_editors/ui_tests.rs`) to `craft-libs` `v1.3.0` (`FieldKind::Heading`, `Role::Group`, `Scale` up to `7500 %` & `ExportMetadata::Copyright`, and closed-field `Select` wheel commit).
- **Measured**: `photocraft_gates` exit 0 (`285.39s`); `photocraft_targeted_tests` **4,887 + 317 passed / 0 failed** (`498.56s`); `photocraft_workspace_tests` **23,196 passed (6 slow, 1 flaky) / 99 skipped / 0 failed** (`2,062.15s`); `photocraft_panic_hunt` **8 passed / 0 failed** (`65.29s`); `photocraft_test_corpus` **3,217 passed / 0 failed** (`1,494.35s`); `photocraft_build_release` (`2,118.68s`) produced `photocraft.exe` 349,821,952 B (`F2D724741D9A86C8`) and `photocraft-cli.exe` 148,545,536 B (`08A14B63779FC6AA`), CLI `0.24.6 (dev build, 92f5bdc2b)`, smoke `EXITED: 0`; `craft-libs v1.3.0` suites **103 / 6,459 + 162 / clippy exit 0 / 29,506 passed**.
- See [Release Notes v1.6.5](https://github.com/ussoewwin/photocraft/releases/tag/v1.6.5) for details.

## Version 1.6.4

- **Added**: **automatic pruning of missing recent files on `NotFound` open failures (`8eff91c6b9`).** Added `#[cfg(not(target_arch = "wasm32"))] pub fn prune_missing_recent(&mut self, path: &str)` in `crates/ui-egui/src/app/files.rs:50-58` and wired it into both synchronous opens (`crates/ui-egui/src/file_open.rs:355-361`, `open_path_placed`) and background document-open failures (`crates/ui-egui/src/jobs_ui.rs:721-725`, `JobOutcome::Failed`). When `std::fs::metadata(path)` fails with `std::io::ErrorKind::NotFound`, `remove_recent(path)` drops the stale entry from `ui.recent_files`, `prefs.file_handling.recent_files`, and `thumbnail_cache`, while existing unreadable files (`PermissionDenied`, corrupt payloads, etc.) remain listed.
- **Tested**: added `opening_a_missing_recent_file_removes_it_from_recent_list` (`crates/ui-egui/src/menus.rs:254-280`) and updated `recent_grid_and_list_read_failures_keep_the_reason_without_repeating_the_path` (`crates/ui-egui/src/file_open/unreadable_alert_tests.rs:331-332`) to expect `recent_files` pruning when the target file is missing. Targeted checks: `cargo nextest run -p photocraft-ui-egui --test-threads 4 -E "test(open_recent) or test(home_recent) or test(unreadable_alert)"` (**33 passed / 0 failed**).
- **Documented**: recorded the recent-file pruning design, upstream convergence status (`crates/ui-shell` at `0` diff against `upstream/main`), and merge verification matrix in [`md/prune-missing-recent-files.md`](md/prune-missing-recent-files.md), `md/upstream-merge-procedure.md`, and `md/README.md` (`bb294658ab`, alongside `craft-libs` `493418563a`).
- **Measured**: full `photocraft_all` suite at `8eff91c6b9`: `photocraft_gates` exit 0 (`4,063.9s`); `photocraft_targeted_tests` **4,785 + 275 passed / 0 failed**; `photocraft_workspace_tests` **22,824 passed (6 slow, 1 flaky) / 102 skipped / 0 failed**; `photocraft_panic_hunt` **8 passed / 0 failed**; `photocraft_test_corpus` **3,208 passed / 0 failed**; `photocraft_build_release` (`3,473.60s`) produced `photocraft.exe` 344,673,792 B (`D4ACBF9D78DD6291`) and `photocraft-cli.exe` 146,512,384 B (`59FD511ECB903390`), CLI `0.24.6 (dev build, 8eff91c6b)`, smoke `WINDOW: PhotoCraft` (`4/4` backup SHA-256 verified); `craft-libs` stays pinned at `4647d76758` (`v1.2.9`).
- See [Release Notes v1.6.4](https://github.com/ussoewwin/photocraft/releases/tag/v1.6.4) for details.

## Version 1.6.3

- **Changed**: **upstream main (`dd5bf443c1..6f2c920b2f`) is merged at behind 0 (`bdb0c0ce46`), with `craft-libs` (`256a4795cc..4647d76758`, `112cb2c596..bb100acc47`) pinned at `4647d76758` (`v1.2.9`).** 777 upstream photocraft commits (469 non-merge; 519 files, `+30,253 / -1,936`) and 693 upstream craft-libs commits (409 non-merge; 566 files, `+32,056 / -2,535`) arrive. All `46+2` manifest references and `107` `Cargo.lock` entries move to `4647d76758`, `egui` to `131f0f905fe8836407e92f2d7a3628133e2bcb6e`, and `winit` to `60d49bec0ab21a0f085dd0f89587771d42fdeda4`.
- **Merged**: **8 conflicts resolved across manifests and code (`bdb0c0ce46`, 42 kept files differing from both parents).** `crates/io/src/lib.rs` releases `admission_guard` before upstream's cancellable `text_import::prepare(..., ctl)`; `crates/ui-egui/src/dialogs/file_ui/print.rs` keeps the remembered-settings comment beside upstream's CMYK `colorHandling` fallback; `crates/ui-egui/src/panels/layer_transfer.rs` and `tests.rs` preserve fork `mask`, `viewport`, `armed`, `st_has_selection`, `move_blocked`/`layer_box`, and `selection`/`cut`/`target` parameters alongside upstream `prepared_target`, `PointerStatus`, `retire_released_viewports`, and `DropTarget`.
- **Fixed**: **post-merge adaptation (`2971165f9d`, 4 files).** `crates/engine-paint/src/cmd/pick_cmds.rs` passes `pasteboard = true` to `layers_hit` in `pick_target_with_locked`; `crates/ui-egui/src/panels/layer_transfer.rs` sets `viewport: egui::ViewportId::ROOT` in `panel_transfer`; `crates/ui-egui/src/canvas/document_windows.rs` removes the redundant per-window `layer_transfer::finish` call in `extra_windows`; `crates/ui-egui/src/panels/layer_transfer/tests.rs` populates `mask` and `viewport` on the six new upstream `Transfer` test literals.
- **Measured**: `photocraft_gates` exit 0 (`123.79s`); `photocraft_targeted_tests` **4,785 + 275 passed / 0 failed** (`490.13s`); `photocraft_workspace_tests` **22,823 passed (6 slow) / 102 skipped / 0 failed** (`2,104.09s`); `photocraft_panic_hunt` **8 passed / 0 failed** (`28.32s`); `photocraft_test_corpus` **3,208 passed / 0 failed** (`77.0s`); `photocraft.exe` 344,673,280 B (`C1E5B01E906FF524`) and `photocraft-cli.exe` 146,512,384 B (`3D67F65DD0C0C686`), CLI `0.24.6 (dev build, 2971165f9)`, smoke `EXITED: 0`; `craft-libs v1.2.9` suites **103 / 6,301 + 162 / clippy exit 0 / 29,138 passed**.
- See [Release Notes v1.6.3](https://github.com/ussoewwin/photocraft/releases/tag/v1.6.3) for details.

## Version 1.6.2

- **Changed**: **craft-libs `7308f0f600..0b16064e66` is merged on the craft-libs side and pinned here.** 205 upstream commits (105 non-merge; 156 files, `+5,259 / -458`) arrive in `0b16064e66`, which merges upstream `112cb2c596`. All 46 `craft-libs` references move to `0b16064e66`, egui to `c81dc5608eb54a4c3ab3894ac1bc4401a1c1befe` (upstream `fd9dda9600`) and winit to `e5ef8d206d4534296b198ea1299011910e785874` (upstream `cc975aa3af`). This tree's own upstream `main` stood at `dd5bf443c1`, already contained in `59139499bf`, so no photocraft merge was needed.
- **Merged**: **one conflict, `crates/color-transform/src/space.rs`, resolved to upstream's text; the §3.8 audit is clean (dropped 0 / lost 0).** The helper `close` differs only in its loop binding (`cell` vs upstream's `v`); the fork carries no behaviour there. `crates/engine-core/Cargo.toml` and `crates/ipp/Cargo.toml` move with the rest of the pins, and `Cargo.lock` is regenerated against the pushed craft-libs revision.
- **Fixed**: **`canvas::move_ui::tests::a_costly_drag_shows_a_snapshot_and_its_drop_redraws_where_the_layers_land` no longer assumes the drag's snapshot render has not finished (`a62c9a1c9d`).** The test now asserts the shown document hides the moving layer when the snapshot arrived inside the drag's first frame, and reads the picture from `snapshot.picture` when a frame already drained the channel — the same rule upstream adopted for the sibling test in `2fe0d48f4c`. No assertion was removed or weakened.
- **Measured**: `photocraft_gates` exit 0 (`998.9s`, parity 672/672 live); `photocraft_targeted_tests` **4,670 + 252 passed / 0 failed**; `photocraft_workspace_tests` **22,148 passed (6 slow, 1 flaky) / 102 skipped / 0 failed** (`3,641.9s`); `photocraft_panic_hunt` exit 0; `photocraft_test_corpus` exit 0 (`1,786.5s`); `photocraft.exe` 342,131,712 B (SHA-256 `B8CCC0909AEC2559...`) and `photocraft-cli.exe` 146,109,440 B (`C340B5BC2D1B2401...`), CLI `0.24.6 (dev build, a62c9a1c9)`; craft-libs design lint **103**, fork tests **6,158 passed / 2 skipped**, clippy exit 0, workspace **28,741 passed / 79 skipped**.
- See [Release Notes v1.6.2](https://github.com/ussoewwin/photocraft/releases/tag/v1.6.2) for details.
## Version 1.6.1

- **Changed**: **upstream main (`da0bdc938d..dd5bf443c1`) is merged at behind 0 (`59139499bf`).** The round takes upstream 0.24.6 (version bump `d7e3a39ee1`), the blend-mode preview kept in an edge-revealed Layers dock (`#22767`), dialog title-strip handling pinned to craft-libs (`#22763`), pen Alt-handle resume (`#22758`), autosave and retouch fixes, and the `craft-tablet` pen reader with `crates/tablet` removed. All 46 `craft-libs` references move to `ussoewwin/craft-libs` `7308f0f600` (= craft-libs v1.2.7), egui to `c4550042e06a4bb43b2c453464b21e247e295dff`, winit to `3fd7ae64762f82a73b78bd24f453f82c4291067d`.
- **Merged**: **craft-libs (`ef25197973..7308f0f600`, 268 upstream commits, 264 files `+11,129 / -1,153`) merges with zero conflicts and a clean §3.8 audit (dropped 0 / lost 0).** On the photocraft side the conflicts are the four manifests and `Cargo.lock`: upstream declarations are kept with every pin at `7308f0f600`.
- **Fixed**: **`Copy Layers to Document` keeps the fork's `selection` / `cut` / `target` beside upstream's `centerOutside`, and the input strip keeps its Space-release bookkeeping under the complexity lint (`ef25197973`).** `cut_source` and `check_layered` carry the cut's work; `last_press_of`, `space_release_of` and `LastPressCounts` carry the press bookkeeping. The straight-alpha snapshot test uploads its own 1x1 picture after clearing the cache the drag's background render had filled (`d3949ab75c`); no assertion changed.
- **Measured**: `photocraft_gates` exit 0 (`743.4s`); `photocraft_targeted_tests` **4,670 + 252 passed / 0 failed**; `photocraft_workspace_tests` **22,148 passed (6 slow) / 102 skipped / 0 failed** (`1,839.6s`); `photocraft_panic_hunt` exit 0 (`60.9s`); `photocraft_test_corpus` **711 passed / 0 failed** (`89.6s`); `photocraft.exe` 342,054,400 B (SHA-256 `E20641E048BD3096…`) and `photocraft-cli.exe` 146,072,576 B (`7531BD982BE720CE…`), CLI `0.24.6 (dev build, 59139499b)`, smoke `WINDOW: PhotoCraft`; craft-libs design lint **103**, fork tests **6,139 passed / 2 skipped**, clippy exit 0, workspace **28,615 passed / 79 skipped**.
- See [Release Notes v1.6.1](https://github.com/ussoewwin/photocraft/releases/tag/v1.6.1) for details.

## Version 1.6.0

- **Changed**: **upstream main (`892970771c..da0bdc938d`) is merged at behind 0 (`35409e3102`, follow-up `7ca5180788`).** 1,241 upstream commits in two merges (450 files `+26,348 / -1,901` in the first, 16 files in the follow-up) bring the current upstream tree. All 44 `craft-libs` references move to `ussoewwin/craft-libs` `933fb49765` (= craft-libs v1.2.6), egui to `c4550042e06a4bb43b2c453464b21e247e295dff` and winit to `3fd7ae64762f82a73b78bd24f453f82c4291067d` (= `craft::egui_fork::REV`).
- **Merged**: **the fork's capabilities stay intact across 16 resolved conflicts and 3 repair files (`8f357d710d`).** `Tool::Sam3Select`, `Tool::LamaCleaner`, the Move guard (`clear_move_blocked`), the Quick Selection badge on the brush ring, the localized font names and the single-instance fence stay; `lift` stays `pub(crate)` for the cross-document copy.
- **Fixed**: **three test expectations adapted to craft-libs' new defaults.** Layers thumbnails now default to Small (`af1bdbc222`), and the edge-reveal strips no longer move the canvas between the two hidden states.
- **Measured**: `cargo xtask gates` 9/9 exit 0; targeted pack 250 passed; workspace **21,701 passed / 102 skipped / 0 failed**; `panic_hunt` 8 passed; `test-corpus` all ok; `photocraft.exe` 336,185,856 B (SHA-256 `FF2AD201BBD1E24F...`) and `photocraft-cli.exe` 144,605,184 B (`D26B9B3865F8993C...`), CLI `0.24.4 (dev build, 8f357d710)`, smoke `WINDOW: PhotoCraft`; craft-libs four suites 29 / 6,011 / clippy 0 / 27,866.
- See [Release Notes v1.6.0](https://github.com/ussoewwin/photocraft/releases/tag/v1.6.0) for details.

## Version 1.5.9

- **Changed**: **upstream main (`6e4738d463..892970771c`) is merged at behind 0 (`512975e9a1`).** `916` upstream commits (`517` non-merge; `391` files changed, `+25,236 / -2,399` lines) introduce upstream `#12925` `QuickSelectionMode`, Info panel document memory sizes (`ee6975637b`), Windows Print driver Properties button (`6706c23641`), Grayscale Curves PSD import (`fa9583c73b`, `4f6e70963b`), RAW Develop part caching (`0f39add8e6`), Move/Free Transform shape-layer selection retention (`2108ab4529`), `672 of 672 menu items live (100.0%)`, `craft::egui_fork::REV = c4550042e06a4bb43b2c453464b21e247e295dff`, and `craft-libs v1.2.5` (`b850473458`).
- **Merged**: **all fork capabilities stay intact across `38` dual-modified files and `22` resolved conflicts while retiring `#11837`.** Adopted upstream `#12925` `QuickSelectionMode` (`state/tool_options.rs`, `cursor_policy.rs`, `tools/retouch_ui/bar/select.rs`, removing `quick_selection_mode_bar_tests.rs` and `bar_mode`), preserved `Tool::Sam3Select`, `Tool::LamaCleaner`, `select_and_mask`, and `PHOTOCRAFT_NO_UPDATE_CHECK`, and realigned all `craft-libs` pins (`103` `Cargo.lock` entries, `44+2` manifest refs) to `ussoewwin/craft-libs` `b850473458`.
- **Fixed**: **SAM3/LaMa `selection_mode` adaptation, `LegacyInput` prefs parsing, `wasm32` monotonic clocks, Define Custom Shape pairing, and 6 UI tests (`79a38feffa`, `767101e3ef`, `5eea8c9192`, `1e336bf9d5`).** Restored `Tool::Sam3Select`/`Tool::LamaCleaner` dispatch beside `#12925`, updated `prefs/saved.rs` (`LegacyInput`), switched `prefs_ui/save.rs` & `app/frame.rs` to `web_time::Instant`, removed `.full_width().beside_next()` from `__shapePreview` with `.beside()` on `"name"` (`filter_dialog.rs`, `pen_dialogs.rs`), and aligned `move_mods`, Scrubby Zoom (`ZoomDrag::START = 12.0`), `Shift+Tab`/`Tab` (`EDGE_REVEAL_STRIP = 10.0`), `PolygonLasso` `Ctrl` (`cmd_move_cursor`), `QuickSelection` empty-selection badge, and floating `info` panel hint tests.
- **Measured**: `photocraft_gates` exit 0 (`617.52s`); `photocraft_targeted_tests` **4,493 + 250 passed / 0 failed** (`482.14s`); `photocraft_workspace_tests` **21,138 passed (6 slow, 1 flaky) / 0 failed / 102 skipped** (`2,307.72s`); `photocraft_panic_hunt` **8 passed / 0 failed** (`85.55s`); `photocraft_test_corpus` (`--release --features corpus,heif`) **3,102 passed / 0 failed** (`1,488.33s`); `photocraft.exe` (`333,325,312 B`, `042FEEB558A1015B`) and `photocraft-cli.exe` (`143,710,208 B`, `39AF75771B251549`) built and verified (`photocraft-cli 0.24.3 (dev build, 1e336bf9d)`, 4/4 backup match, smoke `WINDOW: PhotoCraft`); `craft-libs v1.2.5` suites **29 / 5,935 + 148 / exit 0 / 27,617** passed.
- See [Release Notes v1.5.9](https://github.com/ussoewwin/photocraft/releases/tag/v1.5.9) for details.

## Version 1.5.8

- **Changed**: **upstream main (`5f38b7ea0d..921d1e6072`) is merged at behind 0 (`19757ed53d`).** `408` upstream commits (`204` non-merge; `456` files changed, `+11,436 / -151,257` lines across parents) introduce `Tool::SelectionBrush` (`73` tools total), `672 of 672 menu items live (100.0%)`, Layers panel greyed filter bar placement in pending crops (`#21144`), Color Dynamics & Dual Brush fixes (`#14289`, `#17315`), Indexed/Bitmap brush fidelity (`#17604`), pencil/brush Shape Dynamics (`#17626`), Layers menu reordering (`#17254`), `craft::egui_fork::REV = 6efc317490d9aaac118cd7a2bc9471b0a2eca96d`, and upstream `craft-libs v1.2.4` (`086f04bd7f`, including dynamic `windows.data.pdf.dll` loading in `winprint`).
- **Merged**: **all fork capabilities stay intact across `42` dual-modified files and `17` resolved conflicts.** Preserved fork `Sam3Select` and `LamaCleaner` beside `SelectionBrush` (`73 tools` across `README.md`, `state.rs`, `state/tool.rs`, `prefs.rs`, `toolbar.rs`, `retouch_ui.rs`), fork `selection_op` and `quick_selection_badge` for `QuickSelection` (`#11837`/`#16822`) alongside `SelectionBrush`'s `+`/`−` ring (`#20339`/`#16848`), `clear_move_blocked()` beside `#19855` in `move_tool.rs`, and realigned all `craft-libs` pins (`99` `Cargo.lock` entries, `44+2` manifest refs) to `ussoewwin/craft-libs` `086f04bd7f` while retiring temporary fork helpers superseded upstream (`content_rects`, `Glyph`, and `#17660` outer `LayerFilterBar`).
- **Fixed**: **post-merge `PaintTool` borrow, toolbar scroll offset, `#21144` filter bar placement, SelectionBrush Caps Lock crosshair, and dynamic `winprint` test (`ee708d6702`, `733bbf2eff`, `7a7d530e08`).** Borrowed `self.state.borrow_mut()` for `SelectionBrush` Escape cancellation in `paint_tool.rs`, scrolled the `Customize Toolbar` list viewport when locating row 19 (`Tool::Crop`) in `customize_toolbar_inline_shortcut_tests.rs`, removed the outer `LayerFilterBar` in `panels/layers.rs` (`layers()`) so `LayersPanel` renders identically across normal and crop states (`crop_layers_panel_commit_tests`), scoped `SelectionBrush` badges in `brush_cursor.rs` to the brush ring so Caps Lock keeps `PreciseCrosshair`, and updated `windows_delay_loads.rs` to assert non-load-time import for dynamically loaded `windows.data.pdf.dll` (`craft-libs` `32fb22de8c`).
- **Measured**: `photocraft_gates` exit 0 (`913.69s`); `photocraft_targeted_tests` **4,375 + 210 passed / 0 failed** (`860.26s`); `photocraft_workspace_tests` **20,553 passed (6 slow, 1 flaky) / 0 failed / 102 skipped** (`1,913.63s`); `photocraft_panic_hunt` **8 + 1 passed / 0 failed** (`75.92s`); `photocraft_test_corpus` (`--release --features corpus,heif`) **35 + 1,330 + 1 + 239 + 782 + 701 passed / 0 failed** (`1,572.22s`); `photocraft.exe` (`325,338,624 B`, `2620B8B093840CF7`) and `photocraft-cli.exe` (`142,197,248 B`, `72F040D31D673D42`) built and verified (`photocraft-cli 0.24.2 (dev build, 7a7d530e0)`, 4/4 backup match, smoke `EXITED: 0`); `craft-libs v1.2.4` suites **29 / 5,357 + 135 / exit 0 / 25,535** passed.
- See [Release Notes v1.5.8](https://github.com/ussoewwin/photocraft/releases/tag/v1.5.8) for details.

## Version 1.5.7

- **Changed**: **upstream main (`914cf666d9..418946bfbb`) is merged at behind 0 (`8c0b2de3f1`).** 720 upstream commits (421 non-merge; 441 files changed, +28,872 / -1,858 lines) bring `Tool::EditToolbar` (`#17833`), locked-layer move drags (`#19855`), Screen Mode floating-window restoration (`ScreenModeReturn`), brightness-adaptive brush cursor rings (`RingTone`, `DARK_RING_LUMA`), Background Eraser line tracking, missing-font panel refresh (`#18326`), `craft::egui_fork::REV = f587623d46802985d60616a8fe0137913e8f16c9`, and Artboard smart guides (`#19826`).
- **Merged**: **all fork capabilities stay intact across 39 dual-modified files and 8 resolved conflicts.** Kept fork tools (`LaMaCleaner`, `SamSelect`), `DEFAULT_TOOLBAR` checks beside upstream `workflow_presets_sharing_a_name_are_refused` (`#17777`), `document_windows.rs` viewport ID tracking, `move_tool.rs` `clear_move_blocked()` with `with_app` closure (`35731791ff`), and aligned all `craft-libs` references (98 `Cargo.lock` entries; `Cargo.toml`, `crates/engine-core/Cargo.toml`, `crates/ipp/Cargo.toml`) to `ussoewwin/craft-libs` `8f00aad601` (`craft-libs v1.2.3`) with menu parity at `671 of 671 menu items live (100.0%)`. On the pinned `craft-libs v1.2.3` (`a9619090c0..8f00aad601`), `crates/ui-contract/src/runtime/windows.rs` retired the fork's temporary `Record::os_reported` guard and adopted upstream's `follow_touch` / `touching` + `injected::held_button` lost-button filter directly (leaving only a 1-line comment delta against upstream), while `crates/font-manager/src/picker/rows.rs` threaded `RowText { text, auto }` into `style_sample()` (`6ffe1cfb8c`).
- **Fixed**: **post-merge UI layout, atlas/artboard tests, and concurrent PSD import lock ordering (`4e169547fc`, `0c0b0729d1`).** Updated `tool_presets_row_icon_tests.rs` and `toolbar_quick_mask_icon_tests.rs` to match `(TextureId, Rect)` UV coordinates for shared SVG atlas pages (`#4275`), wired `ArtboardItem::content` (`collect_board_content`), `ArtboardEvent::HandOff`, and label-drag tests for `ArtboardRules::PHOTOSHOP.move_by_label` (`#19827`), unified `LayerFilterBar` placement between `crop_rows` and `layers()` (`crop_layers_panel_commit_tests` `#17660`), and released `psd_gate::AdmissionGuard` before `text_import::prepare` in `crates/io/src/lib.rs` so no-type PSD imports never wait behind a held text engine.
- **Measured**: `photocraft_gates` exit 0 (`673.56s`); `photocraft_targeted_tests` **4,361 + 210 passed / 0 failed** (`689.1s`); `photocraft_workspace_tests` **20,289 passed (5 slow) / 0 failed / 102 skipped** (`2,060.27s`); `photocraft_panic_hunt` **8 passed / 0 failed** (`57.31s`); `photocraft_test_corpus` (`--release --features corpus,heif`) **1 + 35 + 1,326 + 1 + 229 + 782 + 700 passed / 0 failed** (`1,218.95s`); `photocraft.exe` (`324,107,776 B`, `09559260990958C3`) and `photocraft-cli.exe` (`142,048,256 B`, `5A70E05ECBAAB396`) built and verified (`photocraft-cli 0.24.1 (dev build, 0c0b0729d)`, 4/4 backup match, smoke `WINDOW: PhotoCraft`); craft-libs suites **29/29, 5,246+132, exit 0 clippy, 24,946/24,946**.
- See [Release Notes v1.5.7](https://github.com/ussoewwin/photocraft/releases/tag/v1.5.7) for details.

## Version 1.5.6

- **Changed**: **upstream main (`48be1a73a0..f70dc2b6f6`) is merged at behind 0 (`5a9eb99bb5`).** 133 upstream commits (110 files changed, +4,028 / -436 lines) bring the menu wiring to `671 of 671` live items, the Image Processor settings reader that names an unescaped ampersand instead of a generic syntax error, and the upstream release-build and CI changes. Upstream `craft-libs` `d056a1a1f9` is merged as well (21 commits, behind 0, `dropped_upstream=0` / `lost_fork=0`).
- **Merged**: **all fork capabilities stay intact across `14` dual-modified files and `5` resolved conflicts.** `crates/ui-egui/src/dialogs/image_processor_ui/settings.rs` takes upstream's lenient reader, `docs/parity-checklist.md` and `docs/scorecard.md` are upstream's regenerated tables (`671 / 671`), and all 44 `craft-libs` references move to `ussoewwin/craft-libs` `bd781e62f8` with `egui` at `399fc6e0ea65059e37de680f11ebbd177bf7d4ff` (= `craft::egui_fork::REV`).
- **Fixed**: **the upstream PSD text-dependency tests are restored verbatim (`5a9eb99bb5`).** The fork's serialising mutex was the wrong remedy; the cause was `cargo test`'s default thread count, so the pipeline now pins `RUST_TEST_THREADS=4` and `crates/io/tests/it/psd_import_file.rs` matches upstream byte for byte.
- **Measured**: `photocraft_gates` 9/9 steps exit 0 (`98.33s`); targeted packs **4,250 + 179 passed / 0 failed** (`423.19s`); workspace suite **19,677 passed (5 slow, 1 flaky) / 0 failed / 102 skipped** (`1,581.25s`); `panic_hunt` exit 0 (`20.32s`); `test-corpus` (`--release --features corpus,heif`) **700 passed / 0 failed** (`81.79s`); `photocraft.exe` (`320,222,208 B`, `4C19316D41B427BC`) and `photocraft-cli.exe` (`141,607,936 B`, `237F608DC054E99D`) built and verified (`photocraft-cli 0.23.1 (dev build, 5a9eb99bb)`, 4/4 product backup match, smoke `EXITED: 0`); craft-libs suites **28/28, 4,836/4,836, 129/129, 22,860/22,860** (`2,467.49s`).
- See [Release Notes v1.5.6](https://github.com/ussoewwin/photocraft/releases/tag/v1.5.6) for details.

## Version 1.5.5

- **Changed**: **upstream main (`03fe6eab0..44f38f0aa`) is merged at behind 0 (`df069eab65`).** 315 upstream commits (198 non-merge; 300 files changed, +15,069 / -765 lines) add `View | Show | Artboard Names` (`665 -> 666 of 666` menu items live), read-only `.tx` tiled MIP-mapped TIFF support, Rotate View command-drag handoff to Move, General preference warning-dialog reset UI (`#18919`), working-space Color Range / Replace Color evaluation, and Block/Background Eraser & Polygonal Lasso refinements.
- **Merged**: **all fork capabilities stay intact across `30` dual-modified files and `3` resolved conflicts.** `crates/ui-egui/src/canvas/tools/move_tool.rs` keeps `app.clear_move_blocked()` before upstream's `self.drag_only` early return, `docs/parity-checklist.md` (`666 / 666`) and `docs/scorecard.md` (`9 of 208` unread settings) align with upstream metrics, and all 42 `craft-libs` references move to `ussoewwin/craft-libs` `e35a156926` (`craft-libs v1.2.2`, `1f440e36b2`).
- **Fixed**: **locale-independent `reset_warning_dialogs_tests` AccessKit harness (`39d6327746`).** Set `"interface.language": "en"` inside `harness` in `crates/ui-egui/src/prefs/reset_warning_dialogs_tests.rs` so upstream's `"Automatically Check for Updates"` checkbox assertion passes reliably on Japanese Windows hosts.
- **Measured**: `photocraft_gates` 9/9 steps exit 0 (`573.17s`); targeted packs **3,805 + 144 passed / 0 failed** (`477.83s`); workspace suite **18,027 passed (5 slow, 2 flaky) / 0 failed / 103 skipped** (`2,405.85s`); `panic_hunt` **8 passed / 0 failed** (`134.31s`); `test-corpus` (`--release --features corpus,heif`) **3,012 passed / 0 failed** (`2,940.38s`); `photocraft.exe` (`313,394,176 B`, `D3E99CDECDEC3D51`) and `photocraft-cli.exe` (`140,642,816 B`, `41BC9298E92B7845`) built and verified (`photocraft-cli 0.23.1 (dev build, 39d632774)`, 4/4 backup match, 15s GUI smoke `WINDOW:`).
- See [Release Notes v1.5.5](https://github.com/ussoewwin/photocraft/releases/tag/v1.5.5) for details.

## Version 1.5.4

- **Changed**: **upstream main (`3ad08ee9c..3c0f99d02`) is merged at behind 0 (`b000083fa`).** 526 upstream commits (308 non-merge; 373 files changed, +20,477 / -1,552 lines) bring Indic script filtering in font pickers (`PICKER_SCRIPTS`), live menu additions (`663 -> 665 of 665`), Gradient Fill / Pattern Fill improvements, Brush Preset recent row fixes, and HDR Toning / Quick Export updates.
- **Merged**: **fork features stay intact beside upstream updates (`27` files differing from both parents).** `crates/ui-egui/src/tools/type_tool/fonts.rs` preserves both the fork's Japanese UI `english_font_names` rule and upstream's `PICKER_SCRIPTS`; all 42 `craft-libs` pins in `Cargo.toml` move to `ussoewwin/craft-libs` `466d69537f` (`craft-libs v1.2.1`), with `egui` updated to `861d60a65c50` (`craft::egui_fork::REV`) and `winit` to `0dfcec0eb62f`.
- **Fixed**: **post-merge CI docs and CMYK tests aligned (`29a94b6df`, `2f770c0c5`, `cc326bd91`).** Regenerated `docs/parity-checklist.md` and `docs/scorecard.md` (`cargo xtask parity` / `scorecard`), and adapted FOGRA39 / working-CMYK test tolerances and pinned snapshots to `craft-libs` PR #4055 (`ab87db1a15`, 49-point BToA trilinear tables).
- **Measured**: `photocraft_gates` all 9 steps passed (`1,589.26s`); workspace suite **17,631 passed (5 slow) / 0 failed / 103 skipped** (`2,396.19s`); `panic_hunt` **8 passed / 0 failed**; `test-corpus` (`--release --features corpus,heif`) **2,986 passed / 0 failed / 21 ignored**; `photocraft.exe` (`312,531,968 B`) and `photocraft-cli.exe` (`140,388,352 B`) built and verified (`photocraft-cli 0.23.1 (dev build, cc326bd91)`, 15s GUI smoke `EXITED: 0`).
- See [Release Notes v1.5.4](https://github.com/ussoewwin/photocraft/releases/tag/v1.5.4) for details.

## Version 1.5.3

- **Fixed**: **canvas drags follow the pointer again.** The window layer now releases only buttons the OS reported as held, so a drag that arrives through the application's own input is not cancelled between passes.
- **Changed**: **craft-libs is pinned to 8a6e380dff.** That revision carries the release fix; the canvas move, Auto-Select, free-transform, marquee and tablet trials were run against it.
- **Checked**: **17,008 workspace trials passed**, with 5,409 trials in the UI package and 12 canvas regression trials passing on their own.
- See [Release Notes v1.5.3](https://github.com/ussoewwin/photocraft/releases/tag/v1.5.3) for details.

# Changelog

PhotoCraft's release history, newest first. Every release has full notes on GitHub; the last line of
each entry links to them.

## Version 1.5.2

- **Changed**: **upstream main at 2026-12-01 is merged.** 135 commits, 122 files, +8,784 / -554, 84 issues named:
  Layer Edges drawn inside each targeted layer with snapping kept inside fractional bounds and thin outlines kept
  at low zoom, Smart Objects' Edit Contents opening the top-most selected object (#18464), the New Document glyph
  preset cards (#18413), Fill scripts that clear a tile at a pixel no longer using up the layer limit, and the
  panic hunt split out with Linux Rayon pools capped (#18439).
- **Fixed**: **five merge stops resolved by hand.** The settings store's `LegacyFile` takes one slot per path
  (`&[LegacyInput]`), so `parse_legacy_prefs` keeps that signature and `parse_legacy_slots` becomes the delegating
  alias: the store has one parse and the exported name still works. The canvas cancel on a host change takes
  upstream's form, and the caret at a soft wrap takes upstream's upstream-affinity reading in four hunks and its
  trial.
- **Changed**: **the framework pin is `0b064039`, the revision upstream's own manifest pins.** Craft-libs main has
  moved 245 commits past it, and against that main eight canvas drag trials fail at upstream's own tip as well as
  here: six queued pointer moves reach the tool as two, then the first one's position again. The application ships
  the revision upstream tests, and craft-libs v1.1.9 carries the newer work for the round that adopts it.
- **Measured**: the aggregate suite **17,007 passed / 0 failed / 103 skipped** (1,276.114 s); the three binaries the
  aggregate run could not finish, run on their own, **5,625 passed / 0 failed / 12 skipped**; `cargo xtask ci`'s
  fmt, egui-fork, clippy, layers, panel-commands, test-binaries and scorecard **ok**.
- See [Release Notes v1.5.2](https://github.com/ussoewwin/photocraft/releases/tag/v1.5.2) for details.

## Version 1.5.1

- **Fixed**: **a queued control input is answered when the document changes.** The framework pin moves to
  `storytold/craft-libs` `1a5af8fc097d84fdb31dbe12d692dffb85806332`, whose withdrawal now drops the steps that
  would type into the focus: a `ui.key` queued for one document no longer stays in flight after another
  document becomes active, and its waiter is answered with the cancellation. A focus move still leaves a key
  in the input, and a label-addressed click still survives a withdrawal.
- **Measured**: the workspace suite **17,038 passed / 0 failed / 96 skipped** (1,519.445 s).
- See [Release Notes v1.5.1](https://github.com/ussoewwin/photocraft/releases/tag/v1.5.1) for details.

## Version 1.5.0

- **Changed**: **the application rides the current official upstream** - `storytold/photocraft` `main` at
  `1553cd3c9` (315 commits, 160 of them non-merge, over `006b03388`, merged as `9c4bb7238`): 237 files,
  +11,651 / -619 lines. Five files conflicted (`Cargo.toml`, `Cargo.lock`,
  `crates/ui-egui/src/canvas/tests.rs`, `crates/ui-egui/src/tools/brush_cursor.rs`,
  `crates/ui-egui/src/tools/tool_reset.rs`); both sides are kept in each. The framework pin moves to
  `storytold/craft-libs` `f3f4b0039ce9145af5fdabaaf12c8825b1ddd5fa`.
- **Fixed**: **the merge's own breakage** - `LegacyFile` now takes ordered inputs (`paths`, `LegacyInput`),
  the text editor host carries `CaretAffinity` and `TextReplacement`, and the tool-change cancel reads its
  `ToolHostResponse`.
- **Measured**: `cargo xtask ci lint` passes all 9 steps; the workspace suite **17,025 passed / 1 failed /
  96 skipped** (the one failure, `lifecycle_tests::queued_input_is_withdrawn_only_when_the_active_document_changes`,
  is upstream's own `ui.key` path, measured against byte-identical upstream files).
- See [Release Notes v1.5.0](https://github.com/ussoewwin/photocraft/releases/tag/v1.5.0) for details.

## Version 1.4.9

- **Changed**: **the Quick Selection badge now has one implementation** - `storytold/photocraft` added
  `quick_selection_badge` in the merged range (`#16822`); the fork had been computing the same mark inline
  in `brush_cursor.rs`. The duplicate is gone: `cursor_policy::quick_selection_badge` holds the fork's rule
  (the options bar's New / Add / Subtract mode, `#11837`, and the live modifiers) under upstream's name and
  call shape.
- **Measured**: `cargo clippy -p photocraft-ui-egui --all-targets -- -D warnings` exit 0; the twelve
  `test(quick_selection)` trials pass; the workspace suite **16,725 passed / 0 failed / 96 skipped** in
  2,223 s; `cargo xtask ci lint` passes all 9 steps.
- See [Release Notes v1.4.9](https://github.com/ussoewwin/photocraft/releases/tag/v1.4.9) for details.

## Version 1.4.8

- **Changed**: **the application rides the current official upstream** - `storytold/photocraft` `main` at
  `006b03388` (135 commits, 76 of them non-merge, over `71bc74229`, merged as `3cd1ffbb7`): 91 files,
  +3,111 / -995 lines. Four files conflicted (`Cargo.toml`, `Cargo.lock`,
  `crates/ui-egui/src/canvas/paint_tool.rs`, `crates/ui-egui/src/canvas/tools/retouch.rs`) and each keeps both
  sides' work.
- **Changed**: **the shared framework follows this round's `craft-libs`** - `storytold/craft-libs` at
  `36ec57161`, this fork's merge of upstream's `f6aeb6b15` (61 commits), released as `v1.1.6`; all forty-one pins
  move together (`338dbbc8d`), the lock is rewritten by `cargo fetch`, and the `[patch.crates-io]` table takes
  upstream's egui revision `14c39fed1`.
- **Changed**: **the Paint Bucket fills on its release** (#17744) - `PaintState` carries upstream's `bucket`
  beside the fork's Quick Selection `drag`, the press stores the point and the release runs the fill at that
  point; a cancelled press clears it (repair `dd7241826`).
- **Changed**: **Object Selection gets its own cursor** (#12865) - `object_selection_cursor` and its rings arrive
  with the `CursorBadge` import the merged file was missing; the badge match narrows to `Tool::Sam3Select`, and
  the fork's Quick Selection badge stays where the fork put it, in `brush_cursor.rs`.
- **Fixed**: **the Eraser keeps Pressure for Size and Pressure for Opacity across Reset Tool** (#17700).
- **Changed**: **the fork's tools stay reachable** - `Sam3Select` and `LamaCleaner` keep their toolbar slots and
  `sam3_select_cmds` is still exported.
- **Measured:** `cargo xtask ci lint` passes all 9 steps (fmt, egui-fork, clippy, layers, panel-commands,
  test-binaries, scorecard, wasm, i18n); parity and the panic hunt exit 0; the workspace **16,725 passed /
  0 failed / 96 skipped** in 1,548 s, one GPU trial passing on its second attempt
  (`canvas::gpu_canvas::edge_gpu_tests`). The release executables are rebuilt from this tree.
- See [Release Notes v1.4.8](https://github.com/ussoewwin/photocraft/releases/tag/v1.4.8) for details.

## Version 1.4.7

- **Changed**: **the application rides the current official upstream** - `storytold/photocraft` `main` at
  `71bc74229` (221 commits, 119 of them non-merge, over `e0b1d8ff5`, merged as `9360eb141`): 212 files,
  +9,397 / -547 lines. Four files conflicted (`Cargo.toml`, `Cargo.lock`, and two trial files) and each
  keeps both sides' work.
- **Changed**: **the shared framework follows this round's `craft-libs`** - `storytold/craft-libs` at
  `5710be272`, this fork's merge of upstream's `582a88f06` (485 commits), released as `v1.1.5`; all forty-one
  pins move together, the lock is rewritten by `cargo fetch`, and the `[patch.crates-io]` table takes
  upstream's egui revision `14c39fed1`. Two lock entries keep their old revision on purpose
  (`craft-ipp`, `craft-pcraft-format`).
- **Changed**: **the fork's tools stay reachable** - `Tool::ALL` is 72 (upstream's 70 with `Sam3Select` and
  `LamaCleaner`), both sit on the default toolbar, and `sam3_select_cmds` is still exported.
- **Fixed**: **the two trials the merge turned red are answered by measurement** - the Performance row paints
  its percent label once (upstream's own expectation at `71bc74229`), and the tiled task bar is read after the
  frame the press lands in, with the bar required instead of silently optional. Neither product rule changed.
- **Fixed**: **the printing-DLL trial no longer hangs** - the loader is asked only for a file that carries a
  PE image, so a two-byte stub answers instead of opening Windows' "bad image" box. The trial now runs inside
  the full suite.
- **Suites**: the workspace runs **16,627 passed / 0 failed / 96 skipped** in 1,468 s; `cargo xtask ci lint`
  passes all 9 steps (fmt, egui-fork, clippy, layers, panel-commands, test-binaries, scorecard, wasm, i18n);
  parity and the panic hunt exit 0; `cargo xtask test-corpus` reports 1,267, 746 and 670 passed with 0 failed.
  The release executables are rebuilt from this tree (`photocraft.exe` 326,306,816 B, `photocraft-cli.exe`
  91,148,288 B) and both start.
- See [Release Notes v1.4.7](https://github.com/ussoewwin/photocraft/releases/tag/v1.4.7) for details.

## Version 1.4.6

- **Changed**: **the application rides the current official upstream** - `storytold/photocraft` `main` at
  `e0b1d8ff5` (85 commits, 55 of them non-merge, over `4e0f32ad0`, merged as `ba409bd7f`): 75 files,
  +3,877 / -110 lines. No file conflicted.
- **Changed**: **the shared framework follows this round's `craft-libs`** - `storytold/craft-libs` at
  `38cd9c4d7`, this fork's merge of upstream's `07a8c471e` (307 commits); all forty-one pins move
  together and the lock is rewritten by `cargo fetch`.
- **Fixed**: **two upstream rule changes are followed** - a control in a field's row now paints its own
  label (craft-libs `8c807a9a0`), so the Performance page's check box and number field each name the
  row and the trial counts two; and a popover pads by `POPOVER_PAD` (craft-libs `c0461c346`), so the
  paper list shows one row fewer and `reveal` looks before each wheel, winds to the top and steps
  down one line. Both are in `md/2026-11-29-merge-code-05-the-two-regressions.md` with the
  measurement that named each cause.
- **Suites**: the workspace runs **16,387 passed / 0 failed / 97 skipped** in 1,920 s (one trial,
  `windows_print_components_are_detected_by_loading_their_dlls`, hangs only under the full suite and
  passes alone in 0.01 s, so it is reported separately); `cargo xtask ci lint` passes all
  9 steps (fmt, egui-fork, clippy, layers, panel-commands, test-binaries, scorecard, wasm, i18n); parity
  and the panic hunt exit 0; `cargo xtask test-corpus` reports 1,239, 746 and 670 passed with 0 failed.
  The release executable is rebuilt from this tree and starts.
- See [Release Notes v1.4.6](https://github.com/ussoewwin/photocraft/releases/tag/v1.4.6) for details.

## Version 1.4.5

- **Changed**: **the application rides the current official upstream** - `storytold/photocraft` `main` at
  `84263cf4c` (100 commits over `c30e3d397`, merged as `cef38949b`), with three conflicted files: the
  pins and the lock take upstream's side, and the shape writer keeps the fork's single arm, which writes
  the same JSON and omits a zero corner radius.
- **Changed**: **the shared framework follows this round's `craft-libs`** - `storytold/craft-libs` at
  `af4e8181e`, the revision upstream pins; it is an ancestor of this fork's `craft-libs` `c3216f029`, so
  the forty-one pins resolve against the merge cut beside this release.
- **Fixed**: **the framework's moved colour types are followed** - `craft-libs` now defines
  `COLORED_TEXT_LIMIT`, `RangeInk`, `ColorRange` and `ColorRanges` in `runtime/egui/text_ink.rs`; the
  duplicate definitions in `primitives` are gone and the re-export comes from the new home, so the
  adapter hands one type to one type.
- **Fixed**: **`color-ui`'s picker reads context data through the runtime** - the units cell's
  double-click count goes through `runtime::egui::memory`'s `take`, `peek_copy` and `put` instead of
  `ctx.data_mut(..)`, `get_data(..)`-style pairs; the design lint's `contract/memory` rule had named six
  sites and now reports none.
- **Checked**: **nothing was lost in the merge** - the files that differ from both parents are explained
  hunk by hunk in `md/2026-11-29-merge-code-02-photocraft.md`, and the two merges' isolation test is in
  `md/2026-11-29-merge-code-00-index.md`.
- **Suites**: the workspace runs **16,296 passed / 0 failed / 96 skipped**; `cargo xtask ci lint` passes
  all 9 steps; parity and the panic hunt exit 0; `cargo xtask test-corpus` reports 1,239, 746 and 670
  passed with 0 failed. The release executable is rebuilt from this tree and starts.
- **Written down**: `md/2026-11-29-merge-code-00-index.md` links the five documents, the upstream
  inventory of 1,384 and 100 commits included.
- See [Release Notes v1.4.5](https://github.com/ussoewwin/photocraft/releases/tag/v1.4.5) for details.

## Version 1.4.4

- **Changed**: **the application rides the current official upstream** - `storytold/photocraft` `main`
  at `8d7c1f833` (207 commits over `904374406`, merged as `581eb807b`), with five conflicted files each
  resolved to keep both sides: the pins, the lock, the options' tracked model, the retouch bar's
  selection row and the retouch trials.
- **Changed**: **the shared framework follows this round's `craft-libs`** - `storytold/craft-libs` at
  `51fcc3b04` for the 44 pins, the merge this release cut alongside; `craft::egui_fork::REV` is
  `932a73b2`, matching the `[patch.crates-io]` entries.
- **Fixed**: **the framework's new APIs are followed** - the number and check cells take `Bind<'_, T>`;
  `ShapeGeometry::Triangle` carries `corner_radius`, kept by the whole-pixel conversion and by
  `shape.create`'s params; and the SAM options row binds through `bind_tracked!`, so an idle frame no
  longer moves the tool options revision.
- **Checked**: **nothing was lost in the merge** - 21 files differ from both parents, each explained
  hunk by hunk in `md/2026-11-28-merge-code-02-photocraft.md`, and the fork's features are intact:
  Quick Selection's New / Add / Subtract with its outline drag, LaMa Cleaner, SAM Selection, the
  refused-Move bookkeeping and the Japanese-name rule for font families.
- **Suites**: the workspace runs **16,132 passed / 0 failed / 96 skipped**; `cargo xtask ci lint`
  passes all 9 steps; parity and the panic hunt exit 0; `cargo xtask test-corpus` reports 744 and 670
  passed with 0 failed. The release executable is 333,945,856 bytes, starts, and shows its `PhotoCraft`
  window.
- **Written down**: `md/2026-11-28-merge-code-00-index.md` links the five documents, the upstream
  inventory of 328 and 207 commits included.
- See [Release Notes v1.4.4](https://github.com/ussoewwin/photocraft/releases/tag/v1.4.4) for details.

## Version 1.4.3

- **Changed**: **the application rides the current official upstream** - `storytold/photocraft` `main`
  at `702da0278` (19 commits over `984c304b2`): the merge-queue batch #17136 (#14621, #15962,
  #17117), the toolbar footer memo #17143, the color-settings text gamma work and the
  channel-calculation trials, with PhotoCraft's own features kept on top.
- **Changed**: **the shared framework follows this round's `craft-libs`** - `storytold/craft-libs` at
  `c0977ad61` for the 41 framework crates, the merge this release cut alongside; `git merge-base
  --is-ancestor c0977ad61 HEAD` in the craft-libs checkout exits 0, so `cargo xtask craftlibs on`
  patches the crates from that tree.
- **Checked**: **nothing was lost in the merge** - the mechanical audit against the merge base
  reports 0 upstream files dropped and 0 fork files lost, and the merge itself carried no conflict.
- **Suites**: the workspace runs **15,898 passed / 0 failed / 96 skipped**; check, clippy, format,
  layers, panel-commands, wasm, parity and the panic hunt all exit 0; `cargo xtask test-corpus`
  reports 744 passed and 670 passed with 0 failed. The release executable is 333,083,648 bytes,
  starts, and shows its `PhotoCraft` window.
- **Written down**: `md/2026-11-27-round-4-merge.md` holds the merge, the pin and each measurement.
- See [Release Notes v1.4.3](https://github.com/ussoewwin/photocraft/releases/tag/v1.4.3) for details.

## Version 1.4.2

- **Changed**: **the application rides the current official upstream** - `storytold/photocraft` `main`
  at `984c304b2` (53 commits over `eff5ee712`), with PhotoCraft's own features kept on top: LaMa
  Cleaner, SAM 3.1 selection, the quick-selection mode bar in the options bar, dragging selected
  pixels between documents, the Japanese interface and its font names.
- **Fixed**: **the Quick Selection badge reaches the cursor once** - the framework gives the badge on
  whichever pointer the Painting Cursors setting draws, with the mode the options bar shows (⇧ adds,
  ⌥ subtracts), and upstream's second mark of the ring is removed; the two upstream trials now state
  the rule the pointer follows, so New adds with ⇧ and ⌥ with nothing selected changes nothing.
- **Changed**: **the shared framework follows this round's `craft-libs`** - `storytold/craft-libs` at
  `a46af76c7` for the framework crates, with that line's Space-on-release rule.
- **Checked**: **nothing was lost in the merge** - a three-way audit against the merge base reports 0
  of 36 upstream files and 0 of 190 fork files dropped, and every line both sides added is present;
  the one difference on purpose is the badge line.
- **Suites**: the workspace runs **15,869 passed / 0 failed / 96 skipped**; check, clippy, format,
  layers, panel-commands, wasm and parity all exit 0. The release executable is 333,062,144 bytes
  (sha256 `31B2D8C1...`), starts, and shows its window.
- **Written down**: `md/2026-11-27-round-2-merge.md` holds the merge, the audit and each of the
  round's findings with its measurement.
- See [Release Notes v1.4.2](https://github.com/ussoewwin/photocraft/releases/tag/v1.4.2) for details.

## Version 1.4.1

- **Changed**: **the application rides the current official upstream** - `storytold/photocraft` `main`
  at `eff5ee712` (50 commits over `f0205ae33`, of which 27 are change commits), with PhotoCraft's own
  features kept on top: LaMa Cleaner, SAM 3.1 selection, the quick-selection mode bar in the options
  bar, dragging selected pixels between documents, the Japanese interface and its font names.
- **Fixed**: **the two places the merge met keep both sides** - the Remove command's trials keep the
  fork's selection trial beside upstream's smart-object trial, and the tool menu keeps upstream's
  Vertical Type Mask branch, with its measured selection table, and the fork's SAM Selection in the
  same list.
- **Changed**: **the shared framework follows upstream's pin** - `storytold/craft-libs` at `5c30761a8`
  (the `next` line) for the framework crates and `249a41bd9` for `craft-develop`.
- **Checked**: **nothing was lost in the merge** - a three-way audit against the merge base reports 0
  of 52 upstream files and 0 of 190 fork files dropped, and the 10 files both sides touched keep every
  added line of both (255 upstream, 490 fork); the fork-only files stay at 87.
- **Suites**: the workspace runs **15,845 passed / 0 failed / 96 skipped**; check, clippy, format,
  layers, panel-commands, wasm and parity all exit 0. The release executable is 331,762,176 bytes,
  builds, starts and shows its window.
- See [Release Notes v1.4.1](https://github.com/ussoewwin/photocraft/releases/tag/v1.4.1) for details.

## Version 1.4.0

- **Changed**: **the application rides the current official upstream** - `storytold/photocraft` `main`
  at `f0205ae33` (254 commits over `a3915ab2f`, of which 141 are change commits), with PhotoCraft's own
  features kept on top: LaMa Cleaner, SAM 3.1 selection, the quick-selection mode bar in the options
  bar, dragging selected pixels between documents, the Japanese interface and its font names.
- **Changed**: **the shared framework follows upstream's pin** - `storytold/craft-libs` at `5c30761a8`
  (the `next` line) for the framework crates and `249a41bd9` for `craft-develop`, so the application
  builds against the revisions upstream itself pins.
- **Fixed**: **the Move tool's refused press keeps its document** - a press a lock refuses records the
  point, the layer, the document and the window that owned it, so the press cannot become a
  cross-document transfer by accident (#11971).
- **Fixed**: **the smart-filter stage trial runs where its cache is its own** - it moved to the
  global-state trials, which run one at a time, instead of sharing a process with the parallel screen
  trials.
- **Suites**: the workspace runs **15,782 passed / 0 failed / 96 skipped**; `cargo xtask test-corpus`
  reports 670 passed / 0 failed / 11 ignored; check, clippy, format, layers, panel-commands, wasm,
  parity and the panic hunt all exit 0. The release executable builds and starts.
- See [Release Notes v1.4.0](https://github.com/ussoewwin/photocraft/releases/tag/v1.4.0) for details.

## Version 1.3.9

- **Changed**: **the application rides the current official upstream** - `storytold/photocraft` `main`
  at `e22facf45` (108 commits, of which 63 change commits), with PhotoCraft's own features kept on
  top: LaMa Cleaner, SAM 3.1 selection, the quick-selection mode buttons in the options bar,
  dragging selected pixels between documents, and the localized Japanese font names.
- **Changed**: **the shared framework is pinned at `3656e8aaa4`** (`storytold/craft-libs`, the `next`
  line) with `craft-develop` at `249a41bd93` (the `main` line) and egui at `a87d00caa`
  (`storytold/egui`), so one checkout satisfies every revision the application pins.
- **Changed**: **the lock file records both sides of the merge**, so the pinned revisions and the
  upstream additions resolve together.
- **Suites**: the workspace runs **15,460 passed / 0 failed / 96 skipped** (one GPU timing trial
  passed on its retry); `cargo xtask test-corpus` exits 0 with 670 passed / 0 failed / 11 ignored.
- See [Release Notes v1.3.9](https://github.com/ussoewwin/photocraft/releases/tag/v1.3.9) for details.

## Version 1.3.8

- **Changed**: **the application rides `storytold/photocraft` `main` at `e56522780`**, with
  PhotoCraft's own features kept on top: LaMa Cleaner, SAM 3.1 selection, the quick-selection mode
  buttons in the options bar, dragging selected pixels between documents, and the localized
  Japanese font names.
- **Changed**: **the shared framework is pinned at `5c5e0d52c3`** (`storytold/craft-libs`, the
  `next` line) with `craft-develop` at `249a41bd93` (the `main` line), so one checkout satisfies
  every revision the application pins.
- **Fixed**: **a GPU trial's process abort on this Windows driver is retried once**, so a suite run
  reports the trial's own result instead of the driver's exit code.
- **Changed**: **the smart-filter stage trial now lives with the process-wide state trials**, where
  it takes its turn instead of sharing a process with 1,200 parallel trials. Its assertions are
  unchanged.
- **Suites**: the workspace runs **15,362 passed / 0 failed / 96 skipped** (one GPU trial passed on
  its retry); `cargo xtask test-corpus` exits 0 with 670 passed / 0 failed / 11 ignored.
- See [Release Notes v1.3.8](https://github.com/ussoewwin/photocraft/releases/tag/v1.3.8) for details.

## Version 1.3.7

- **Changed**: **the application now rides the current official upstream** - `storytold/photocraft`
  `main` at `dbad7de99a`, bringing the Adjustment Brush tool, the rewritten font picker, the
  floating-document window title bar and the toolchain pin at Rust 1.100. PhotoCraft's own features
  stay on top of it unchanged: LaMa Cleaner, SAM 3.1 selection, the quick-selection mode buttons in
  the options bar, dragging selected pixels between documents, and localized Japanese font names.
  The tools a user can pick now number 72, which is what the README, `Tool::ALL` and the trial over
  both report.
- **Changed**: the shared framework is pinned at
  [`8d436f486a`](https://github.com/storytold/craft-libs/commit/8d436f486a2e890930ffdf10b602935feb492c97)
  (was `aa8a00a3`); the fork's `next` carries both of `storytold/craft-libs`' lines, so one checkout
  satisfies every revision the application pins.
- **Fixed**: **a face that maps its icons into the private-use areas no longer breaks the font
  picker** - a patched face such as a Nerd Font lists those codepoints first, and the sample was
  laid out in the interface face, which has no glyph for them (`No glyph for U+F030 (U+F030) in
  Proportional`). Samples now skip the private-use areas.
- **Fixed**: **the engine's split into `engine-core` no longer leaves the fork's own trials
  broken** - a bare `Session::new()` installs no command there, so the LaMa Cleaner, SAM 3.1
  selection and move-tool trials answered `NotInstalled`; they start from
  `crate::install::session()` now. A compile does not catch this one, only the trials do.
- **Fixed**: **the preferences trials run in the interface language they assert** - upstream's new
  rows are looked up by the English words they paint, and a Japanese interface paints Japanese;
  the shared test harness opens those pages in English, and the application still follows the
  user's own language.
- **Tests**: 14,851 tests pass (`cargo nextest run --workspace`), clippy is clean under
  `-D warnings`, the web build checks 20 crates plus the HEIF encoder, and the PSD/ATN/XCF corpora
  run 667 trials green.
- See [Release Notes v1.3.7](https://github.com/ussoewwin/photocraft/releases/tag/v1.3.7) for details.

## Version 1.3.6

- **Fixed**: **`Edit > Transform > Skew` now reads ゆがみ** - it read 斜体 ("italic"), which is a
  type-style word rather than a transform. The two hints that belong to it follow:
  `Set horizontal skew` and `Set vertical skew` read 水平方向のゆがみを設定 and 垂直方向のゆがみを設定.
- **Fixed**: **`Edit > Transform > Distort` now reads 多方向に伸縮** - it read ゆがみ, the same word
  the `Filter > Distort` submenu already uses, so two different commands read as one tool. The
  submenu keeps ゆがみ: the command is translated by its own command id
  (`edit.transform.distort`), the submenu title by the plain `Distort` row.
- **Changed**: both rows now live in the Japanese catalog this repository carries itself
  (`crates/ui-egui/i18n/fork/ja/photocraft.tsv`), which `crates/ui-egui/build.rs` embeds with or
  without a craft-i18n checkout, and which wins over a checkout for the same locale. The file the
  v1.3 rows went into (`crates/ui-egui/src/i18n/ja.tsv`) is read by no build.
- **Tests**: `i18n::tests::the_fork_settles_the_transform_submenu_in_japanese` pins the three rows
  and runs without a checkout.
- See [Release Notes v1.3.6](https://github.com/ussoewwin/photocraft/releases/tag/v1.3.6) for details.

## Version 1.3.5

- **Changed**: the app is built against the PhotoCraft fork of the shared UI framework
  ([`ussoewwin/craft-libs`](https://github.com/ussoewwin/craft-libs), branch `next`), pinned at
  [`aa8a00a3`](https://github.com/ussoewwin/craft-libs/commit/aa8a00a35f90cbfae071762c21d86523607f09bf)
  (was `18ffc0751`). Nothing else in the application changed; the visible difference comes from the
  framework.
- **Fixed**: **the menu titles in the window's title bar no longer overflow** - the bar reports the
  width its titles actually take (`MenuBar::own_width`, `MenuBarOutput::titles_width`) and the title
  bar declares it (`TitleBar::leading_width`), so `Window` and `Help` stay reachable. Measured: a
  2000 × 1083 window left 439 px for titles that measure 446.8 px.
- **Fixed**: **a declared width of zero is no declaration** - a host that has not measured yet reports
  `0`, and the leading region must not be laid out at zero points for it.
- See [Release Notes v1.3.5](https://github.com/ussoewwin/photocraft/releases/tag/v1.3.5) for details.

## Version 1.3.4

- **Added**: **the LaMa Cleaner downloads its model on first use** - when `big-lama.onnx` is missing,
  `paint.lamaCleaner` fetches it into `plugins/lama-cleaner/models` and the first stroke works with no
  manual step. The download streams through a `.part` file, checks `Content-Length`, reports progress
  every 10 s and lands with a rename; `ureq` 2 with rustls keeps the helper pure Rust.
- **Changed**: every path is derived from the preferences plug-ins folder or the helper's own
  location, so the same build works on any machine, and a shipped helper carries the same download
  path.
- **Fixed**: an explicit `--model` or `PHOTOCRAFT_LAMA_MODEL` that names a missing file stays an
  error; a mistyped path is never quietly replaced by a download.
- **Measured**: with the local copy deleted, the first stroke downloaded 198.4 MiB, loaded it on CUDA
  in 8.75 s and finished the command in 37 s; the steady state stays at 87-95 ms per stroke through
  the resident worker. The model is redistributed byte-identical (SHA-256
  `1faef5301d78db7dda502fe59966957ec4b79dd64e16f03ed96913c7a4eb68d6`) with its full attribution
  chain on Hugging Face.
- See [Release Notes v1.3.4](https://github.com/ussoewwin/photocraft/releases/tag/v1.3.4) for details.

## Version 1.3.3

- **Added**: **SAM Selection downloads its pack on first use** - when the 1.74 GB HSWQ ConvRot INT8
  pack is missing, `select.sam3` fetches it into `plugins/sam3/models`, with the same `.part`
  streaming, `Content-Length` check, progress lines and final rename. `CRAFT_SAM3_PACK` still wins:
  when it is set, no download is attempted.
- **Changed**: a failed download reports the helper's stderr tail plus the manual download URL, so the
  next step is in the error itself.
- **Tests**: a new engine test pins the search order and the folder a download lands in.
- See [Release Notes v1.3.3](https://github.com/ussoewwin/photocraft/releases/tag/v1.3.3) for details.

## Version 1.3.2

- **Added**: **the SAM Selection tool** - SAM 3.1 open-vocabulary detection and interactive
  segmentation, implemented end to end in pure Rust on CUDA from a 1.74 GB HSWQ ConvRot INT8 pack. A
  click, a box drag or a text prompt such as `face:3, person` turns an object into a canvas selection;
  a resident `--serve` worker keeps the pack in VRAM and caches the resized frame.
- **Measured**: masks against the reference oracle cosine 0.9999990-0.9999995, refine IoU 0.999968,
  box-prompt IoU 1.000000, text end-to-end IoU 0.999968 - all inside the f16 noise floor. Speed: pack
  load 15.2 s once per worker, backbone 12.3-13.5 s per frame, 123-204 ms per interactive prompt.
- **Changed**: `localized_families` no longer waits for the font scan on a UI frame, so the type-tool
  font menu stays responsive while faces are enumerated; the SAM labels resolve from the tree rather
  than the catalog pin.
- See [Release Notes v1.3.2](https://github.com/ussoewwin/photocraft/releases/tag/v1.3.2) for details.

## Version 1.3.1

- **Changed**: **the LaMa Cleaner runs on the GPU** - CUDA with an automatic DirectML then CPU
  fallback, and the model stays loaded in a resident helper, so a stroke costs about 90 ms instead of
  paying a 6.7-8.6 s model load every time.
- **Fixed**: CUDA and cuDNN runtimes are found through `CUDA_PATH` / `CUDNN_PATH`, the Program Files
  layouts and `PATH`, with no PATH setup needed, and every DLL in those folders is preloaded - cuDNN
  9.26 ships one that ONNX Runtime's own list omits, which used to fail the first convolution.
- **Changed**: a provider that cannot run the model is replaced by the next one and the same patch is
  re-run, so a stroke completes slower instead of failing.
- See [Release Notes v1.3.1](https://github.com/ussoewwin/photocraft/releases/tag/v1.3.1) for details.

## Version 1.3

- **Fixed**: **the Japanese `Edit > Transform` labels** - `Skew` read 斜体 ("italic") and `Distort`
  read ゆがみ (the word the `Filter > Distort` submenu already used), so two different commands read
  as the same tool. They are now ゆがみ and 多方向に伸縮, and the shared `Distort` row keeps ゆがみ for
  the submenu.
- **Changed**: English and every other locale are untouched; only the Japanese catalog changed.
- See [Release Notes v1.3](https://github.com/ussoewwin/photocraft/releases/tag/v1.3) for details.

## Version 1.2

- **Added**: **native Japanese typography** - family names resolve from the OpenType `name` table
  (platform 3, language `0x0411`, record 16 then record 1), so the UI shows 游ゴシック, メイリオ,
  ＭＳ ゴシック, HG行書体 and their like instead of ASCII fallbacks. `TypePrefs.show_font_names_in_english`
  now defaults to `false`, and a Japanese UI prioritises localized names.
- **Added**: **dynamic Japanese glyph preview** - a font picker whose face covers Hiragana samples
  あいうえお instead of `AaBbCc`, including the 40 pt banner in the font options panel.
- **Added**: **Japanese visual classification** in `crates/text/src/font_class.rs` - Mincho and Song
  faces as serif, Gothic and Meiryo as sans serif, 行書 / 楷書 / 草書 / 隷書 / 勘亭流 as script,
  textbook and pop faces as handwritten.
- **Docs**: the full architecture is in `md/japanese-font-typography-specification.md`.
- See [Release Notes v1.2](https://github.com/ussoewwin/photocraft/releases/tag/v1.2) for details.

## Version 1.1

- **Added**: **the LaMa Cleaner inpainting brush** - paint freely over an object, watermark or
  imperfection, release the button, and the region is inpainted in a single undo/redo step, with a
  translucent yellow stroke trail tracking the cursor.
- **Changed**: the pipeline follows IOPaint's parameters - a 128 px minimum context crop that extends
  to 512 px, reflection padding to multiples of 8, 5 px mask dilation and a 3 px feathered edge -
  with the non-masked pixels preserved exactly. The engine is native Rust with ONNX Runtime: no Python
  and no external daemon.
- **Added**: a 1-300 px brush-size slider in the options bar, and the tool at the bottom of the Brush
  flyout on the left toolbar.
- See [Release Notes v1.1](https://github.com/ussoewwin/photocraft/releases/tag/v1.1) for details.

## Version 1.0

- **Added**: **portable single-instance forwarding** - in portable mode a second launch (file
  association, external shell) detects the running process through the IPC single-instance socket and
  lockfile, forwards its file paths to that window and focuses it instead of opening a duplicate.
- **Fixed**: **saving onto cloud drives and WebDAV mounts** - virtual file systems that reject Windows
  directory synchronisation with `os error 50` / `os error 1` no longer abort a save, which now lands
  atomically without a false durability error.
- **Added**: **Quick Selection mode controls** - New, Add and Subtract buttons in the options bar with
  their own vector glyphs and live modifier badges.
- **Fixed**: **the Move tool across tabs and floating windows** - a dragged selection or floating
  layer follows the active origin viewport and drops into the destination document's coordinates.
- **Synced**: upstream parity to `v0.21.0` - smart object import, vertical text alignment, the brush
  preset angle/roundness picker, and graded alpha falloff for the Background Eraser. Layer separation
  verified across all 31 workspace crates.
- See [Release Notes v1.0](https://github.com/ussoewwin/photocraft/releases/tag/v1.0) for details.
