# MCP & Automation Fork Enhancements: Technical Specification

This document specifies the fork-side enhancements added to PhotoCraft's engine commands, selection/fill algorithms, and `photocraft_sync` MCP automation pipeline to improve command discovery, clipping-group layer placement, line-art gap-closing fills, selection-result visibility, and Windows MCP deployment reliability.

- **Key commits:** `9a7b90cf10` (`Add command_list opacity/blend keywords, aboveClipGroup layer placement, and closeGaps for Magic Wand and Paint Bucket`; aligned through `v1.6.8` `c38a9a42f1` / `305d994f03`); `6cf5bfe25c` (`engine-core: report selection bounds, area and delta from selection commands`, 2026-12-16)
- **Cross-repo boundary:** Implemented entirely in PhotoCraft (`crates/algo`, `crates/engine-core`, `crates/engine-paint`, `crates/automation`); `craft-libs` (`v1.3.3` `b095a51cf3`: `crates/automation`, `crates/control`) carries `0` diff for these features.
- **Key files (`v1.6.8` verified line positions):**
  - `crates/engine-core/src/registry.rs:147-148` (`SEARCH_KEYWORDS` entries for `layer.setProps` and `layer.layerStyle.blendingOptions`)
  - `crates/automation/tests/it/mcp.rs:176-212` (`command_list_filters` opacity & blend-mode assertions)
  - `crates/engine-core/src/clip_group.rs:54,332-348` (`top_of`, `new_layer_above_clip_group_exits_the_group_unclipped`)
  - `crates/engine-core/src/new_layer.rs:70-135,229-243` (`NewLayerPosition::AboveClipGroup`)
  - `crates/engine-core/src/cmd/table/model/layer_menu.rs:30` (`layer.new.layer` `params` doc)
  - `crates/algo/src/selection.rs:719-1065,1177,1280` (`flood_fill_with_gap_closing`, `WandMatch.close_gaps`, `bucket_region_rgba8_with_gap_closing`, `wand_region_bucket_with_gap_closing`)
  - `crates/algo/src/selection/tests.rs:845-923` (`gap_closing_bridges_small_line_art_gaps_without_corner_loss_or_diagonal_leaks`)
  - `crates/algo/src/paint.rs:526-570` (`bucket_fill_inks_with_gap_closing`)
  - `crates/engine-core/src/cmd/selection_cmds.rs:203-220,287-338,984` (`MAX_CLOSE_GAPS`, `parse_close_gaps`, `select.magicWand`)
  - `crates/engine-core/src/cmd/selection_cmds/tests.rs:934-964` (`magic_wand_close_gaps_bridges_open_line_art_and_validates_bounds`)
  - `crates/engine-paint/src/cmd/paint_cmds.rs:88-225,574` (`paint.bucket` `closeGaps` handling)
  - `crates/engine-paint/src/cmd/paint_cmds/tests.rs:461-506` (`bucket_close_gaps_fills_gapped_line_art_on_active_layer_and_all_layers`)
  - `crates/engine-core/src/cmd/atn_cmds/steps_layer.rs:604` (refuse `.atn` export when `closeGaps != 0`)
  - `crates/engine-core/src/inspect.rs` (`selection_area`, `selection_summary`, `selection_delta`, `active_selection_delta`; `"selectionArea"` in `document.inspect`)
  - `crates/engine-core/src/cmd/selection_cmds.rs` (`selection_result`; the `set_selection`, `select.magicWand` and `polygon_selection` results)
  - `crates/engine-core/src/cmd/table/core/select_menu.rs` (`select.all` / `select.deselect` / `select.inverse` / `select.rect` results)
  - `crates/engine-core/src/cmd/selection_cmds/tests.rs` (`selection_commands_report_bounds_area_and_delta`)

---

## 1. Overview & Motivation

Four practical bottlenecks surfaced during headless MCP image editing and integrated fork maintenance:

1. **Command discovery for layer opacity and blend mode (`command_list`):**
   Querying `command_list(filter="opacity")` previously missed `layer.layerStyle.blendingOptions` and `layer.setProps` because neither command's `id`/`label` contains `"opacity"` or `"blend mode"`. Adding explicit `SEARCH_KEYWORDS` aliases surfaces both commands immediately while preserving every upstream command id and menu label.
2. **Creating an unclipped layer above an active clip group (`layer.new.layer`):**
   Per Photoshop parity, `layer.new.layer` with `clipToPrevious: false` and `position: "above"` (or omitted) still joins an active clipping group when inserted immediately above a clipped layer. The additive `position: "aboveClipGroup"` option places the new layer directly above the active clip group's topmost clipped member (`clip_group::top_of`) with `clipped: false` (or `true` when `clipToPrevious: true` is explicitly passed), leaving default `"above"` and `"below"` behaviour 100% unchanged.
3. **Contiguous selection and flood fill on sketch line art with small contour gaps (`closeGaps`):**
   Rough illustration scans and pencil outlines often contain 1–6 px gaps where a standard contiguous `select.magicWand` or `paint.bucket` floods out into the canvas. Adding an optional `closeGaps: 0..=32` (default `0`) integer parameter enables morphological barrier closing when `contiguous` is true, leaving `closeGaps = 0` on the untouched upstream flood-fill path.
4. **Selection result visibility (`selectionBounds` / `selectionArea` / `deltaArea`):**
   `select.magicWand` and the other selection-producing commands returned only `{"selected": true}` (or `null`), and `document.inspect` exposed only the bounding box `selectionBounds`; a no-op wand `add` could not be told from one that changed the selection without exporting a PNG and pixel-diffing it outside the MCP. The selection commands updated by `6cf5bfe25c` - `select.magicWand`, `select.colorRange`, `select.similar`, `select.grow`, the `select.modify.*` commands and the polygon selections (`select.lasso` etc.) - return `selectionBounds`, `selectionArea` (pixels with coverage >= 50 % inside the canvas) and `deltaArea` (area minus the area before the call: 0 for a no-op add, negative for a subtract) beside `selected`; `select.all`, `select.deselect`, `select.inverse` and `select.rect` return the same three fields without `selected`; `document.inspect` reports `selectionArea` beside `selectionBounds`. Other selection commands (`select.reselect`, the channel selections and the smart-selection commands) keep their previous result shape.
5. **Paired `photocraft_sync` MCP automation updates:**
   - Automatic `photocraft` MCP deployment (`sync_photocraft_mcp`): copies `target\release\photocraft-cli.exe` to `~/.cargo/bin/photocraft-cli.exe` (rotating any locked live Windows handle to `photocraft-cli.exe.old.<ts>.<pid>`) and executes a sequential stdio JSON-RPC `initialize` -> `tools/list` -> `fork_e2e` suite (`command_list(filter="opacity")`, `layer.new.layer` `position: "aboveClipGroup"`, `select.magicWand` `closeGaps=6`, selection observability: `select.magicWand` `selectionBounds` / `selectionArea` / `deltaArea` and `document.inspect` `selectionArea`, `paint.bucket` `closeGaps=6`) after `photocraft_build_release`, `photocraft_cleanup`, and before `photocraft_release_publish`. It never touches Antigravity's files (no `~/.gemini` config sync).
   - Upstream-resolved conflict scaffold alignment (`_extract_release_facts`): falls back to `git diff <merge_sha>^1 <merge_sha> -- <path>` when `<merge_sha>^2..<merge_sha>` is empty for `--theirs`-resolved conflict files, keeping scaffold generation aligned with `validate_release_notes`.
   - `photocraft_targeted_tests` targeted gate pack: explicitly executes `test(gap_closing) or test(bucket_close_gaps) or test(command_list_filters)` across `photocraft-algo`, `photocraft-engine-paint`, and `photocraft-automation`, the `photocraft-ui-egui` filter pack (`test(prefs::prefs_ui) or test(quick_selection) or test(layer_transfer) or test(font_picker)`), alongside the full `photocraft-engine-core` suite.
   - `photocraft_sync` fork marker guard (`check_photocraft_fork_markers`, 25 markers total) enforced on `photocraft_preflight`, `photocraft_merge`, `photocraft_job_start`, and `photocraft_release_publish`.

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
- ATN action export (`crates/engine-core/src/cmd/atn_cmds/steps_make.rs:776`) skips exporting `position != "above"` because Photoshop descriptors cannot represent `aboveClipGroup`.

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

### 2.4 Selection Result Observability (`selectionBounds`, `selectionArea`, `deltaArea`)

- `inspect::selection_area(sel: &Surface, canvas: Rect) -> u64` counts the GRAY8 selection bytes >= 128 inside the canvas; a surface whose default byte is >= 128 counts the canvas pixels no stored tile covers.
- `inspect::selection_summary(doc)` returns `(Option<[i32; 4]>, u64)` - `selectionBounds` (the same content-bounds numbers as before) and the area; `selection_delta(doc, before_area)` adds `deltaArea = selectionArea - before_area`; `active_selection_delta(s, before_area)` is the same for the active document (or `null` / 0 / 0 without one).
- `document.inspect` gains `"selectionArea"` next to the unchanged `"selectionBounds"`.
- `select.magicWand`, `select.colorRange`, `select.similar`, `select.grow`, the `select.modify.*` commands and the polygon selections (`select.lasso` etc.) return `{"selected": bool, "selectionBounds": null | [x, y, w, h], "selectionArea": N, "deltaArea": D}` through `selection_result` (`crates/engine-core/src/cmd/selection_cmds.rs`); `select.all`, `select.deselect`, `select.inverse` and `select.rect` return `{"selectionBounds", "selectionArea", "deltaArea"}` (`crates/engine-core/src/cmd/table/core/select_menu.rs`; the `noPixels` / `noPixelsAbove50Percent` fields of `select.rect` are kept and merged into that object).
- The change lives entirely in `photocraft` (`crates/engine-core`); `craft-libs` (`crates/automation`, `crates/control`) stays `0` diff.

---

## 3. Guarding Tests & Fork Markers

| Capability | Guarding Tests | Fork Markers (`photocraft_sync`, 12 of 25) |
|---|---|---|
| `command_list` keywords | `crates/engine-core/src/tests.rs` (`search_keywords_name_real_commands`), `crates/automation/tests/it/mcp.rs` (`command_list_filters`) | `mcp_search_keywords_opacity`, `mcp_search_keywords_setprops` |
| `layer.new.layer` `aboveClipGroup` | `crates/engine-core/src/clip_group.rs` (`new_layer_above_clip_group_exits_the_group_unclipped`) | `clip_group_top_of`, `new_layer_above_clip_group`, `layer_menu_above_clip_group` |
| Gap-closing algorithm | `crates/algo/src/selection/tests.rs` (`gap_closing_bridges_small_line_art_gaps_without_corner_loss_or_diagonal_leaks`) | `wand_bucket_close_gaps_algo`, `bucket_close_gaps_algo` |
| `select.magicWand` `closeGaps` | `crates/engine-core/src/cmd/selection_cmds/tests.rs` (`magic_wand_close_gaps_bridges_open_line_art_and_validates_bounds`) | `wand_close_gaps_cmd` |
| `paint.bucket` `closeGaps` | `crates/engine-paint/src/cmd/paint_cmds/tests.rs` (`bucket_close_gaps_fills_gapped_line_art_on_active_layer_and_all_layers`) | `bucket_close_gaps_cmd`, `bucket_close_gaps_atn_guard` |
| Selection result observability | `crates/engine-core/src/cmd/selection_cmds/tests.rs` (`selection_commands_report_bounds_area_and_delta`) | `selection_result_summary` |
| Fork spec document | `md/mcp-fork-enhancements.md` | `mcp_fork_spec_doc` |

---

## 4. Merge Policy

- During `upstream/main` merges, keep all 12 MCP fork markers listed above (25 markers total across `photocraft`) intact and preserve `position: "aboveClipGroup"` in `new_layer.rs` / `layer_menu.rs`, `SEARCH_KEYWORDS` additions in `registry.rs`, `closeGaps` wiring in `algo/src/{selection,paint}.rs`, `selection_cmds.rs`, `paint_cmds.rs`, and `steps_layer.rs`, and the selection result summary (`selection_area` / `selection_summary` / `selection_delta` / `active_selection_delta` and `selectionArea` in `inspect.rs`; `selection_result` in `selection_cmds.rs`; `active_selection_delta` in `select_menu.rs`).
- If upstream extends `layer.new.layer`, `select.magicWand`, or `paint.bucket` `params` strings, merge both options cleanly so `param_schema` round-trip and `no_registry_range_is_left_as_prose` continue to pass without touching upstream defaults or assertions.

---

## 5. Measured Verification (`v1.6.8` / `c38a9a42f1`; baseline `9a7b90cf10`)

Latest integrated verification (`photocraft v1.6.8`, `c38a9a42f1`; `craft-libs v1.3.3`, `b095a51cf3`; `photocraft_sync` MCP `v2.8.1` enforcing autonomous zero-`ask_question` execution):

| Check | Result (`v1.6.8` / `c38a9a42f1`) |
|---|---|
| `photocraft_gates` (`craftlibs status`, `fmt`, `check --workspace --all-targets`, `clippy -D warnings`, `layers`, `panel-commands`, `wasm`, `parity`, `ci lint`; `egui-fork` runs inside `ci lint`) | exit 0 (`988.53s`) |
| `photocraft_targeted_tests` (`engine-core` + `ui-egui` + `algo`/`engine-paint`/`automation::command_list_filters`) | **5,620 (6 slow, 12 skipped) + 375 + 3 passed / 0 failed** (`1,143.66s`) |
| `photocraft_workspace_tests` | **26,201 passed (6 slow) / 101 skipped / 0 failed** (`3,538.03s`) |
| `photocraft_panic_hunt` | **8 passed / 0 failed** (`130.95s`) |
| `photocraft_test_corpus` | **3,422 passed / 0 failed** (`1 + 38 + 1,495 + 2 + 314 + 833 + 739`, `1,820.84s`) |
| `photocraft_build_release` + §6b MCP sync | exit 0 (`2,226.44s`), CLI `0.24.6 (dev build, c38a9a42f)`, 4/4 backup match, live `.old.<ts>.<pid>` rotation (`updated=True, rotated=True, handshake=True, fork_e2e=True, tools=20`) |

Product files (`c38a9a42f1`, `v1.6.8`):
- `photocraft.exe` `369,977,856 B` (`5A69B58485449317`)
- `photocraft.pdb` `25,227,264 B` (`232943553888F8BD`)
- `photocraft-cli.exe` `154,399,232 B` (`8097ED3300953107`)
- `photocraft_cli.pdb` `11,972,608 B` (`9E2EACE6628393B2`)

Initial baseline (`9a7b90cf10`) verification: `photocraft_gates` exit 0 (`2,472.74s`), targeted unit/MCP pack **411 passed / 0 failed** (`462.14s`), `photocraft_targeted_tests` **5,171 + 341 passed**, `photocraft_workspace_tests` **24,420 passed**, `photocraft_panic_hunt` **8 passed**, `photocraft_test_corpus` **3,305 passed**, and direct stdio JSON-RPC E2E check (`photocraft-cli.exe` `548183A50B02380A` / `F7F372B7087ABBD3`, `E2E_VERIFICATION_ALL_OK`).

Selection observability verification (`6cf5bfe25c`, 2026-12-16): `cargo check -p photocraft-engine-core --all-targets` exit 0; `cargo test -p photocraft-engine-core --lib selection_commands_report_bounds_area_and_delta` 1 passed; `cargo test -p photocraft-engine-core --lib cmd::selection_cmds::tests` 40 passed / 0 failed; `cargo clippy -p photocraft-engine-core --all-targets -- -D warnings` exit 0. The full `photocraft_*` suites were not re-run for this commit. The five-check `fork_e2e` suite (including the selection observability check) has not yet been run against a CLI rebuilt from `6cf5bfe25c`: the currently built CLI is the `v1.6.8` build `c38a9a42f`, against which the new check stops with `selection commands do not report selectionArea` (expected).
