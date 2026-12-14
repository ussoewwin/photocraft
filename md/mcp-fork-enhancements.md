# MCP & Automation Fork Enhancements: Technical Specification

This document specifies the fork-side enhancements added to PhotoCraft's engine commands, selection/fill algorithms, and `photocraft_sync` MCP automation pipeline to improve command discovery, clipping-group layer placement, line-art gap-closing fills, and Windows MCP deployment reliability.

- **Key commit:** `9a7b90cf10` (`Add command_list opacity/blend keywords, aboveClipGroup layer placement, and closeGaps for Magic Wand and Paint Bucket`)
- **Cross-repo boundary:** Implemented entirely in PhotoCraft (`crates/algo`, `crates/engine-core`, `crates/engine-paint`, `crates/automation`); `craft-libs` (`crates/automation`, `crates/control`) carries `0` diff for these features.
- **Key files:**
  - `crates/engine-core/src/registry.rs:147-148` (`SEARCH_KEYWORDS` entries for `layer.setProps` and `layer.layerStyle.blendingOptions`)
  - `crates/automation/tests/it/mcp.rs:179-184` (`command_list_filters` opacity & blend-mode assertions)
  - `crates/engine-core/src/clip_group.rs:52-54,301-318` (`top_of`, `new_layer_above_clip_group_exits_the_group_unclipped`)
  - `crates/engine-core/src/new_layer.rs:67-110,170-185` (`NewLayerPosition::AboveClipGroup`)
  - `crates/engine-core/src/cmd/table/model/layer_menu.rs:28` (`layer.new.layer` `params` doc)
  - `crates/algo/src/selection.rs:640-655,717-990` (`flood_fill_with_gap_closing`, `WandMatch.close_gaps`, `bucket_region_rgba8_with_gap_closing`, `wand_region_bucket_with_gap_closing`)
  - `crates/algo/src/selection/tests.rs:845-923` (`gap_closing_bridges_small_line_art_gaps_without_corner_loss_or_diagonal_leaks`)
  - `crates/algo/src/paint.rs:515-558` (`bucket_fill_inks_with_gap_closing`)
  - `crates/engine-core/src/cmd/selection_cmds.rs:202-217,270-318,956-964` (`MAX_CLOSE_GAPS`, `parse_close_gaps`, `select.magicWand`)
  - `crates/engine-core/src/cmd/selection_cmds/tests.rs:933-963` (`magic_wand_close_gaps_bridges_open_line_art_and_validates_bounds`)
  - `crates/engine-paint/src/cmd/paint_cmds.rs:90-220,552-560` (`paint.bucket` `closeGaps` handling)
  - `crates/engine-paint/src/cmd/paint_cmds/tests.rs:460-505` (`bucket_close_gaps_fills_gapped_line_art_on_active_layer_and_all_layers`)
  - `crates/engine-core/src/cmd/atn_cmds/steps_layer.rs:592-594` (refuse `.atn` export when `closeGaps != 0`)

---

## 1. Overview & Motivation

Three practical bottlenecks surfaced during headless MCP image editing and integrated fork maintenance:

1. **Command discovery for layer opacity and blend mode (`command_list`):**
   Querying `command_list(filter="opacity")` previously missed `layer.layerStyle.blendingOptions` and `layer.setProps` because neither command's `id`/`label` contains `"opacity"` or `"blend mode"`. Adding explicit `SEARCH_KEYWORDS` aliases surfaces both commands immediately while preserving every upstream command id and menu label.
2. **Creating an unclipped layer above an active clip group (`layer.new.layer`):**
   Per Photoshop parity, `layer.new.layer` with `clipToPrevious: false` and `position: "above"` (or omitted) still joins an active clipping group when inserted immediately above a clipped layer. The additive `position: "aboveClipGroup"` option places the new layer directly above the active clip group's topmost clipped member (`clip_group::top_of`) with `clipped: false` (or `true` when `clipToPrevious: true` is explicitly passed), leaving default `"above"` and `"below"` behaviour 100% unchanged.
3. **Contiguous selection and flood fill on sketch line art with small contour gaps (`closeGaps`):**
   Rough illustration scans and pencil outlines often contain 1–6 px gaps where a standard contiguous `select.magicWand` or `paint.bucket` floods out into the canvas. Adding an optional `closeGaps: 0..=32` (default `0`) integer parameter enables morphological barrier closing when `contiguous` is true, leaving `closeGaps = 0` on the untouched upstream flood-fill path.
4. **Paired `photocraft_sync` MCP automation updates:**
   - Automatic `photocraft` MCP deployment (`sync_photocraft_mcp`): copies `target\release\photocraft-cli.exe` to `~/.cargo/bin/photocraft-cli.exe` (rotating any locked live Windows handle to `photocraft-cli.exe.old.<ts>.<pid>`), keeps `~/.gemini/antigravity/mcp_config.json` synced, and executes a sequential stdio JSON-RPC `initialize` -> `tools/list` -> `fork_e2e` suite (`command_list(filter="opacity")`, `layer.new.layer` `position: "aboveClipGroup"`, `select.magicWand` `closeGaps=6`, `paint.bucket` `closeGaps=6`) after `photocraft_build_release`, `photocraft_cleanup`, and before `photocraft_release_publish`.
   - Upstream-resolved conflict scaffold alignment (`_extract_release_facts`): falls back to `git diff <merge_sha>^1 <merge_sha> -- <path>` when `<merge_sha>^2..<merge_sha>` is empty for `--theirs`-resolved conflict files, keeping scaffold generation aligned with `validate_release_notes`.
   - `photocraft_targeted_tests` targeted gate pack: explicitly executes `test(gap_closing) or test(bucket_close_gaps) or test(command_list_filters)` across `photocraft-algo`, `photocraft-engine-paint`, and `photocraft-automation` alongside the full `photocraft-engine-core` suite.
   - `photocraft_sync` fork marker guard (`check_photocraft_fork_markers`, 24 markers total) enforced on `photocraft_preflight`, `photocraft_job_start`, and `photocraft_release_publish`.

---

## 2. Implementation Details

### 2.1 `command_list` Search Keywords (`crates/engine-core/src/registry.rs`)

Added two entries to `SEARCH_KEYWORDS` (both referencing commands installed by `photocraft-engine-core`, satisfying `search_keywords_name_real_commands`):

- `("layer.setProps", "Layer Opacity, Fill Opacity, Blend Mode, Visibility, Rename Layer, Clipping Mask, Layer Locks")`
- `("layer.layerStyle.blendingOptions", "Opacity, Fill Opacity, Blend Mode, Blend If, Knockout")`

### 2.2 Clip-Group Exit Placement (`layer.new.layer` `position: "aboveClipGroup"`)

- `clip_group::top_of(doc, id)` returns `group_of(doc, id).last().copied()`.
- `crates/engine-core/src/new_layer.rs` parses `"position": "above" | "below" | "aboveClipGroup"` into `NewLayerPosition`.
- When `NewLayerPosition::AboveClipGroup` is chosen and `top_of(doc, active)` yields the clip group's top layer, `insert_new` inserts `Place::Above` that top layer (`anchor = Some(group_top)`), so `neighbour(doc, id, 1)` is not clipped and `clip_group::settle` leaves the new layer unclipped (`clipped: false`) unless `clipToPrevious: true` is also set.
- ATN action export (`crates/engine-core/src/cmd/atn_cmds/steps_make.rs:772`) skips exporting `position != "above"` because Photoshop descriptors cannot represent `aboveClipGroup`.

### 2.3 Morphological Gap Closing (`closeGaps: 0..=32`)

Implemented cleanly in pure safe Rust (`#![forbid(unsafe_code)]`, zero `.unwrap()`/`.expect()`/`panic!()`):

```text
passable mask (similar(i) && inside(i))
  └─[contiguous && close_gaps > 0]─▶ flood_fill_with_gap_closing (r = close_gaps.div_ceil(2))
       1. dilate_barriers_chebyshev: O(w*h) separable 1D horizontal + vertical Chebyshev dilation (radius r)
       2. seed_open_interior: starts at seed if open, else walks <= r safe-8 steps in passable
          (tiny closed pockets smaller than 2r return Err(pocket) cleanly)
       3. span_flood_closed: 4-connected scanline flood on open interior (closed_barrier == 0)
       4. reexpand_into_passable: <= r safe-8 geodesic BFS steps inside passable (diagonal steps
          require both orthogonal neighbors passable so 1 px diagonal staircases cannot leak)
```

- When `anti_alias` is enabled alongside `close_gaps > 0`, the anti-aliasing fringe pass checks `(close_gaps == 0 || !similar(y * w + x))` so pixels stopped inside a bridged gap stay `0` while real line-art edges retain Photoshop-parity fringe smoothing.
- `select.magicWand` parses `closeGaps` (`0..=32`) via `parse_close_gaps` and passes it in `WandMatch.close_gaps`.
- `paint.bucket` passes `close_gaps` into `bucket_region_rgba8_with_gap_closing` (`sampleAllLayers: true`, RGB/8 & RGB/16), `WandMatch` fallback (`sampleAllLayers: true` other modes/AA), and `bucket_fill_inks_with_gap_closing` (active-layer fills).
- `atn_cmds/steps_layer.rs::fill_to` returns `None` when `closeGaps` is non-zero so `.atn` export never drops the option silently.

---

## 3. Guarding Tests & Fork Markers

| Capability | Guarding Tests | Fork Markers (`photocraft_sync`, 11 of 24) |
|---|---|---|
| `command_list` keywords | `crates/engine-core/src/tests.rs` (`search_keywords_name_real_commands`), `crates/automation/tests/it/mcp.rs` (`command_list_filters`) | `mcp_search_keywords_opacity`, `mcp_search_keywords_setprops` |
| `layer.new.layer` `aboveClipGroup` | `crates/engine-core/src/clip_group.rs` (`new_layer_above_clip_group_exits_the_group_unclipped`) | `clip_group_top_of`, `new_layer_above_clip_group`, `layer_menu_above_clip_group` |
| Gap-closing algorithm | `crates/algo/src/selection/tests.rs` (`gap_closing_bridges_small_line_art_gaps_without_corner_loss_or_diagonal_leaks`) | `wand_bucket_close_gaps_algo`, `bucket_close_gaps_algo` |
| `select.magicWand` `closeGaps` | `crates/engine-core/src/cmd/selection_cmds/tests.rs` (`magic_wand_close_gaps_bridges_open_line_art_and_validates_bounds`) | `wand_close_gaps_cmd` |
| `paint.bucket` `closeGaps` | `crates/engine-paint/src/cmd/paint_cmds/tests.rs` (`bucket_close_gaps_fills_gapped_line_art_on_active_layer_and_all_layers`) | `bucket_close_gaps_cmd`, `bucket_close_gaps_atn_guard` |
| Fork spec document | `md/mcp-fork-enhancements.md` | `mcp_fork_spec_doc` |

---

## 4. Merge Policy

- During `upstream/main` merges, keep all 11 MCP fork markers listed above (24 markers total across `photocraft`) intact and preserve `position: "aboveClipGroup"` in `new_layer.rs` / `layer_menu.rs`, `SEARCH_KEYWORDS` additions in `registry.rs`, and `closeGaps` wiring in `algo/src/{selection,paint}.rs`, `selection_cmds.rs`, `paint_cmds.rs`, and `steps_layer.rs`.
- If upstream extends `layer.new.layer`, `select.magicWand`, or `paint.bucket` `params` strings, merge both options cleanly so `param_schema` round-trip and `no_registry_range_is_left_as_prose` continue to pass without touching upstream defaults or assertions.

---

## 5. Measured Verification (`9a7b90cf10`)

| Check | Result |
|---|---|
| `photocraft_gates` (`fmt`, `egui-fork`, `clippy -D warnings`, `layers`, `panel-commands`, `test-binaries`, `script-hosts`, `scorecard`, `wasm`, `parity`, `i18n`) | exit 0 (`2,472.74s`, 9/10 steps passed) |
| Targeted unit & MCP tests (`algo`, `engine-core`, `engine-paint`, `automation::mcp::command_list`) | **411 passed / 0 failed** (`159 + 166 + 84 + 2`, `462.14s`) |
| `photocraft_targeted_tests` | **5,171 passed (6 slow), 12 skipped** + **341 passed, 9,202 skipped** (`1,443.8s`) |
| `photocraft_workspace_tests` | **24,420 passed (6 slow, 1 flaky retry passed) / 99 skipped / 0 failed** (`5,190.89s`) |
| `photocraft_panic_hunt` | **8 passed / 0 failed** (`75.78s`) |
| `photocraft_test_corpus` | **3,305 passed / 0 failed** (`1 + 38 + 1,451 + 2 + 294 + 802 + 717`, `1,605.49s`) |
| `photocraft_build_release` + §6b MCP sync | exit 0 (`2,347.49s`), CLI `0.24.6 (dev build, 9a7b90cf1)`, 4/4 backup match, live `.old.<ts>.<pid>` rotation (`updated=True, rotated=True, handshake=True`) |
| Direct stdio JSON-RPC E2E check (`~/.cargo/bin/photocraft-cli.exe`) | Verified `command_list(filter="opacity")`, `position: "aboveClipGroup"` (`clipped: false`), `select.magicWand` `closeGaps=6` (`[11, 11, 19, 19]`), and `paint.bucket` `closeGaps=6` (`E2E_VERIFICATION_ALL_OK`) |

Product files (`9a7b90cf10`):
- `photocraft.exe` `354,414,592 B` (`548183A50B02380A`)
- `photocraft.pdb` `24,743,936 B` (`50E1092767DA501E`)
- `photocraft-cli.exe` `150,633,472 B` (`F7F372B7087ABBD3`)
- `photocraft_cli.pdb` `11,874,304 B` (`F5B2ED543B368A14`)
