# 2026-12-22 Upstream Merge Code Index (`v1.7.2` / craft-libs `v1.3.7`)

- **PhotoCraft merge this round:** `0134e4b25d` — upstream `8884ac8b5b` (`648 files changed, 31259 insertions(+), 11022 deletions(-)`), keeping the fork's code across 50 dual-modified files.
- **Post-merge commits after `0134e4b25d`:**
  - `fca7c1d02a` ui-egui: restore uncovered_script_faces in font stack and use BrushPresetPicker::start_size(384x480)
  - `74a2e7711f` photocraft: bump craft-libs rev to 2488e26438c9 for BrushPresetPicker::start_size
  - `0655a83089` docs: refresh parity-checklist.md from cargo xtask parity
- **Pinned `craft-libs` revision:** `2488e26438c9433940fc52546c9b0c4827d2ec7f` (fork main: upstream `51f9512fe1..fc55f798b2` merged at `08ccd985da`, post-merge `2488e26438`, docs `fd50d57643`).
- **Pinned `egui` / `winit`:** `600b52a40c0198f45567e3768eb359182aae7675` / `60d49bec0ab21a0f085dd0f89587771d42fdeda4`
- **Upstream scale:** photocraft `e3f439eeda..8884ac8b5b` = 1,055 commits (644 non-merge); craft-libs `51f9512fe1..fc55f798b2` = 418 commits (297 non-merge).
- **Fork features kept:** the 26 fork markers (`command_ids_sam3_lama`, `quick_selection_badge`, `quick_selection_brush_badge`, `move_tool_pick_cmds`, `windows_dir_flush`, `single_instance_refused`, `prune_missing_recent_*`, `mcp_search_keywords_*`, `clip_group_top_of`, `new_layer_above_clip_group`, `layer_menu_above_clip_group`, `wand_bucket_close_gaps_algo`, `bucket_close_gaps_*`, `lama_cleaner_*`, `mcp_fork_spec_doc`, `selection_result_summary`, `japanese_kana_sample`, `brush_picker_content_size`), with `BrushPresetPicker::start_size(vec2(384.0, 480.0))` preserving initial start-aligned content fit and resize headroom alongside centered reopen after user resize (`#26230`, `#26308`, `#26408`).

## Documents in This Set

1. [01 — craft-libs pin & cross-repo changes](2026-12-22-merge-code-01-craft-libs.md)
2. [02 — PhotoCraft conflict resolutions & post-merge adaptations](2026-12-22-merge-code-02-photocraft.md)
3. [03 — Upstream range & verification inventory](2026-12-22-merge-code-03-upstream-inventory.md)
4. [04 — Upstream code behind each resolution](2026-12-22-merge-code-04-upstream-code.md)
