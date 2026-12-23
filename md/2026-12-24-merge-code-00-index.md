# 2026-12-24 Upstream Merge Code Index (`v1.7.3` / craft-libs `v1.3.8`)

- **PhotoCraft merge this round:** `579a14f1c7` — upstream `8035f0c492` (`476 files changed, 28337 insertions(+), 2612 deletions(-)`), keeping the fork's code across 47 dual-modified files.
- **Post-merge commits after `579a14f1c7`:**
  - `59d891efb0` chore: sync craft-libs pins to `620122c825`
  - `3c82814ef2` fix(shortcuts): align `LamaCleaner` default shortcut with upstream 4-tool `B` group
  - `9720fd9520` fix(tests,gitignore): align `agents_tests` with async `AgentLink` via upstream `InlineJobs` and ignore `/反省文/`
  - `62ef402ed5` fix(tests): align `agent_panel_tests` with async `AgentLink` via upstream `InlineJobs`
  - `df57e07e79` fix(tests): match upstream theme star query in `prefs_ui/tests.rs`
  - `24eb6281be` fix(tests): align `testing::double_click` with upstream `storytold/craft-libs#10849` frame delivery
- **Pinned `craft-libs` revision:** `620122c825caf491407910088f36788f3bcafadf` (fork main: upstream `55a005a043..c3fb99ac7c` merged at `f8d37e8ebe`, post-merge `620122c825`).
- **Pinned `egui` / `winit`:** `3825167ffcd80f99c1c72993f084d7cd86c50ba9` / `60d49bec0ab21a0f085dd0f89587771d42fdeda4`
- **Upstream scale:** photocraft `5f819d12fd..8035f0c492` = 640 commits (444 non-merge); craft-libs `55a005a043..c3fb99ac7c` = 911 commits (686 non-merge).
- **Menu parity:** `711 of 715 menu items live (99.4%).`
- **Fork features kept:** all 26 fork markers intact (`command_ids_sam3_lama`, `quick_selection_badge`, `quick_selection_brush_badge`, `move_tool_pick_cmds`, `windows_dir_flush`, `single_instance_refused`, `prune_missing_recent_*`, `mcp_search_keywords_*`, `clip_group_top_of`, `new_layer_above_clip_group`, `layer_menu_above_clip_group`, `wand_bucket_close_gaps_algo`, `bucket_close_gaps_*`, `lama_cleaner_*`, `mcp_fork_spec_doc`, `selection_result_summary`, `japanese_kana_sample`, `brush_picker_content_size`).

## Documents in This Set

1. [01 — craft-libs pin & cross-repo changes](2026-12-24-merge-code-01-craft-libs.md)
2. [02 — PhotoCraft conflict resolutions & post-merge adaptations](2026-12-24-merge-code-02-photocraft.md)
3. [03 — Upstream range & verification inventory](2026-12-24-merge-code-03-upstream-inventory.md)
4. [04 — Upstream code behind each resolution](2026-12-24-merge-code-04-upstream-code.md)
