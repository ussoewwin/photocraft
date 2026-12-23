# 2026-12-24 — PhotoCraft Conflict Resolutions & Post-Merge Adaptations (`v1.7.3`)

## Merge Commit & Conflicts (`579a14f1c7`)

- Merged upstream `8035f0c492` (`476 files changed, 28337 insertions(+), 2612 deletions(-)`, `47` dual-modified kept files, `8` conflicts resolved):
  - `Cargo.toml`, `crates/engine-core/Cargo.toml`, `crates/ipp/Cargo.toml`, `Cargo.lock`: synchronized to `ussoewwin/craft-libs` via `photocraft_sync_pins`.
  - `crates/engine-core/src/cmd/layer_copy_cmds.rs`: preserved fork `check_layered`, `cut_source`, `selection`/`cut`/`target` params, and `prior_src` snapshot rollback beside upstream's async `land_copies` pipeline.
  - `crates/ui-egui/src/canvas/tools/move_tool.rs`: preserved fork `locked_layer`, `locked_hit_at`, `may_transfer`, `record_refused_press`, and `clear_move_blocked` beside upstream `Kind::LockedDrag` / `Kind::Background(target)` handling.
  - `crates/ui-egui/src/menus/view_cmds/arrange.rs`: preserved fork `TileAllVertically | TileAllHorizontally` pane splitting beside upstream `run_arrange` and `FloatAllInWindows`.
  - `crates/ui-egui/src/panels/tool_commands.rs`: preserved fork `LamaCleaner` and `Sam3Select` variants across `ToolCommand`, `command_of`, and `tool_of`.

## Post-Merge Adaptations (`59d891efb0`, `3c82814ef2`, `9720fd9520`, `62ef402ed5`, `df57e07e79`, `24eb6281be`)

1. **`59d891efb0` — Pin sync:** moved all 49 manifest references and 116 `Cargo.lock` entries to `craft-libs` `620122c825caf491407910088f36788f3bcafadf`.
2. **`3c82814ef2` — `LamaCleaner` shortcut alignment (upstream PR `#21295`):** removed default `"B"` from `LamaCleaner` in `crates/engine-core/src/shell_commands.rs:128` (`None`), `crates/ui-egui/src/panels/tool_commands.rs:70`, and `crates/ui-egui/src/state/tool.rs:389,406` (`'\0'`), restored `crates/ui-egui/src/prefs/prefs_ui/shortcut_capture_tests.rs:150` to the 4-tool upstream list, and dropped obsolete `const BRUSH` / `shift_b_follows_the_reference_sequence` in `crates/ui-egui/src/toolbar_group_order_tests.rs` while keeping `every_selectable_tool_has_a_toolbar_slot`.
3. **`9720fd9520` — `agents_tests.rs` & `.gitignore`:** restored `crates/ui-egui/src/prefs/prefs_ui/agents_tests.rs` to upstream `27daf5bb78` (`.jobs(Arc::new(craft::host::InlineJobs))` for async `AgentLink::sync`) and added `/反省文/` to `.gitignore`.
4. **`62ef402ed5` — `agent_panel_tests.rs`:** restored `crates/ui-egui/src/agent_panel_tests.rs:29` to upstream `27daf5bb78` (`.jobs(std::sync::Arc::new(craft::host::InlineJobs))`).
5. **`df57e07e79` — `prefs_ui/tests.rs`:** restored `theme_star_saves_favorite_and_menu_groups_it` to upstream `27daf5bb78` (selecting the hovered row's `"Add to Favorites"` button via `query_all_by_label`).
6. **`24eb6281be` — `canvas/testing.rs`:** restored `testing::double_click` to upstream `27daf5bb78` (`storytold/craft-libs#10849`: two single-click injections instead of `count=2`).
