# MCP & Automation Fork Enhancements: Technical Specification

This document specifies the fork-side enhancements added to PhotoCraft's engine commands, selection/fill algorithms, and `photocraft_sync` MCP automation pipeline to improve command discovery, clipping-group layer placement, line-art gap-closing fills, selection-result visibility, and Windows MCP deployment reliability.

- **Key commits:** `9a7b90cf10` (`Add command_list opacity/blend keywords, aboveClipGroup layer placement, and closeGaps for Magic Wand and Paint Bucket`; aligned through `v1.7.8` `506ed515e5`); `6cf5bfe25c` (`engine-core: report selection bounds, area and delta from selection commands`, 2026-12-16)
- **Cross-repo boundary:** Implemented entirely in PhotoCraft (`crates/algo`, `crates/engine-core`, `crates/engine-paint`, `crates/automation`); `craft-libs` (`v1.4.2` `d07d6f8530`: `crates/automation`, `crates/control`) carries `0` diff for these features (its only fork delta in those crates is in `crates/automation/tests/it/{control,synthetic}.rs`, unrelated to them).
- **Key files (`v1.7.8` verified line positions at `506ed515e5`):**
  - `crates/engine-core/src/registry.rs:147-148` (`SEARCH_KEYWORDS` entries for `layer.setProps` and `layer.layerStyle.blendingOptions`)
  - `crates/automation/tests/it/mcp.rs:181` (`command_list_filters` opacity & blend-mode assertions)
  - `crates/engine-core/src/clip_group.rs:61,574` (`top_of`, `new_layer_above_clip_group_exits_the_group_unclipped`)
  - `crates/engine-core/src/new_layer.rs:74,123,237` (`NewLayerPosition::AboveClipGroup`, its use in `insert_new` and the `"aboveClipGroup"` parse)
  - `crates/engine-core/src/cmd/table/model/layer_menu.rs:32` (`layer.new.layer` `params` doc)
  - `crates/algo/src/selection.rs:736,815,1068,1310` (`bucket_region_rgba8_with_gap_closing`, `wand_region_bucket_with_gap_closing`, `flood_fill_with_gap_closing`, `WandMatch` with `close_gaps`)
  - `crates/algo/src/selection/tests.rs:865` (`gap_closing_bridges_small_line_art_gaps_without_corner_loss_or_diagonal_leaks`)
  - `crates/algo/src/paint.rs:579` (`bucket_fill_inks_with_gap_closing`)
  - `crates/engine-core/src/cmd/selection_cmds.rs:258,260` (`MAX_CLOSE_GAPS`, `parse_close_gaps`, `select.magicWand`)
  - `crates/engine-core/src/cmd/selection_cmds/tests.rs:995` (`magic_wand_close_gaps_bridges_open_line_art_and_validates_bounds`)
  - `crates/engine-paint/src/cmd/paint_cmds.rs:120,1740` (`paint.bucket` `closeGaps` handling and its spec)
  - `crates/engine-paint/src/cmd/paint_cmds/tests.rs:461` (`bucket_close_gaps_fills_gapped_line_art_on_active_layer_and_all_layers`)
  - `crates/engine-core/src/cmd/atn_cmds/steps_layer.rs:614` (refuse `.atn` export when `closeGaps != 0`)
  - `crates/engine-core/src/inspect.rs` (`selection_area`, `selection_summary`, `selection_delta`, `active_selection_delta`; `"selectionArea"` in `document.inspect`)
  - `crates/engine-core/src/cmd/selection_cmds.rs` (`selection_result`; the `set_selection`, `select.magicWand` and `polygon_selection` results)
  - `crates/engine-core/src/cmd/table/core/select_menu.rs` (`select.all` / `select.deselect` / `select.inverse` / `select.rect` results)
  - `crates/engine-core/src/cmd/selection_cmds/tests.rs:1027` (`selection_commands_report_bounds_area_and_delta`)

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
   - Automatic `photocraft` MCP deployment (`sync_photocraft_mcp`): copies `target\release\photocraft-cli.exe` to `~/.cargo/bin/photocraft-cli.exe` (rotating any locked live Windows handle to `photocraft-cli.exe.old.<ts>.<pid>`) and executes a sequential stdio JSON-RPC `initialize` -> `tools/list` -> `fork_e2e` suite (`command_list(filter="opacity")`, `layer.new.layer` `position: "aboveClipGroup"`, `select.magicWand` `closeGaps=6`, selection observability: `select.magicWand` `selectionBounds` / `selectionArea` / `deltaArea` and `document.inspect` `selectionArea`, `paint.bucket` `closeGaps=6`) passing a temporary directory for `--automation-read-root` and `--automation-write-root` (per upstream AGENTS rule 18) after `photocraft_build_release`, `photocraft_cleanup`, and before `photocraft_release_publish`. It never touches Antigravity's files (no `~/.gemini` config sync). `photocraft_sync` MCP `v2.27.1` (16 tools: 15 canonical + single-call `photocraft_release_finalize`; adding `v2.27.0`/`v2.27.1` fork-only `v[1-9].Y.Z` max-semver `ussoewwin` tag selection + `--no-tags` on all upstream fetches, fail-closed deletion-safe `commit_fix` staging with `auto_fmt` `rustfmt` rollback & index reset, `[toolchain]` preflight + failed-stage-aware `<merge>^2` `HEAD` `_diagnose_stale_toolchain_clippy`, and `_diagnose_dirty_parity_checklist`, on top of `v2.23.0` `C:\Program Files\PhotoCraft` overwrite deploy, `v2.24.1` `photocraft_release_finalize` with post-push `release-notes-*.md` write in `v2.26.1`, `v2.25.0` `_sync_remote_main_trusted` eliminating `pull --ff-only` untrusted-remote self-deadlock, `v2.26.1` `_is_valid_upstream_skew_test_adaptation` / `_diagnose_upstream_skew_failures` treating verified newer `craft-libs` as baseline, `v2.26.2` 50ms `_check_loopback_duplicate_host` & `_diagnose_loopback_http_filter`, and `v2.18.0`–`v2.22.1` guards: failure-path `NO-STOP`, locale alignment, `PROCEDURE DEVIATION REFUSED`, `FORK TEST CLOBBER REFUSED`, `STALE CRAFT-I18N CHECKOUT`, `ROUND DOCS n/5`, 3-pass `<125k` scaffold compaction, pure-.NET `product_guard.ps1` `Get-FileSha256` with `$ErrorActionPreference='Stop'`, runner `import re` + pure-Python `.git/HEAD` fallback, and direct `logf` `LEDGER REFUSED` logging) also pairs `photocraft_job_start` with the reactive waiter `wait_job.py` (built-in Win32 hang watchdog), enforces the 24h `state/poll-guard.json` circuit breaker, enforces 1:1 README/MCP marker sync via `fork_marker_registry_sync`, tracks active rounds with `state/active-round.json` (`NO-STOP` banner injection), and falls back non-interactively to Windows Git Credential Manager (`manager`) in `run_git_push` when `gh.exe` lacks `workflow` scope.
   - Upstream-resolved conflict scaffold alignment (`_extract_release_facts`): falls back to `git diff <merge_sha>^1 <merge_sha> -- <path>` when `<merge_sha>^2..<merge_sha>` is empty for `--theirs`-resolved conflict files, keeping scaffold generation aligned with `validate_release_notes`.
   - `photocraft_targeted_tests` targeted gate pack: explicitly executes `test(gap_closing) or test(bucket_close_gaps) or test(command_list_filters)` across `photocraft-algo`, `photocraft-engine-paint`, and `photocraft-automation`, the `photocraft-ui-egui` filter pack (`test(prefs::prefs_ui) or test(quick_selection) or test(layer_transfer) or test(font_picker) or test(workspace_ui) or test(workspace_dock)`), alongside the full `photocraft-engine-core` suite.
   - `photocraft_sync` fork marker guard (`check_photocraft_fork_markers`, 26 markers total) enforced on `photocraft_preflight`, `photocraft_merge`, `photocraft_job_start`, and `photocraft_release_publish`.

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
- ATN action export (`crates/engine-core/src/cmd/atn_cmds/steps_make.rs:844`) skips exporting `position != "above"` because Photoshop descriptors cannot represent `aboveClipGroup`.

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

| Capability | Guarding Tests | Fork Markers (`photocraft_sync`, 12 of 26) |
|---|---|---|
| `command_list` keywords | `crates/engine-core/src/tests.rs` (`search_keywords_name_real_commands`), `crates/automation/tests/it/mcp.rs` (`command_list_filters`) | `mcp_search_keywords_opacity`, `mcp_search_keywords_setprops` |
| `layer.new.layer` `aboveClipGroup` | `crates/engine-core/src/clip_group.rs` (`new_layer_above_clip_group_exits_the_group_unclipped`) | `clip_group_top_of`, `new_layer_above_clip_group`, `layer_menu_above_clip_group` |
| Gap-closing algorithm | `crates/algo/src/selection/tests.rs` (`gap_closing_bridges_small_line_art_gaps_without_corner_loss_or_diagonal_leaks`) | `wand_bucket_close_gaps_algo`, `bucket_close_gaps_algo` |
| `select.magicWand` `closeGaps` | `crates/engine-core/src/cmd/selection_cmds/tests.rs` (`magic_wand_close_gaps_bridges_open_line_art_and_validates_bounds`) | `wand_close_gaps_cmd` |
| `paint.bucket` `closeGaps` | `crates/engine-paint/src/cmd/paint_cmds/tests.rs` (`bucket_close_gaps_fills_gapped_line_art_on_active_layer_and_all_layers`) | `bucket_close_gaps_cmd`, `bucket_close_gaps_atn_guard` |
| Selection result observability | `crates/engine-core/src/cmd/selection_cmds/tests.rs` (`selection_commands_report_bounds_area_and_delta`) | `selection_result_summary` |
| Fork spec document | `md/mcp-fork-enhancements.md` | `mcp_fork_spec_doc` |

The full 26-marker inventory is in [md/README.md](README.md) (`Fork markers still required after a merge (26)`): beside these 12 MCP markers it lists the fork's other markers, among them `japanese_kana_sample` (2026-12-19), `brush_picker_content_size` (2026-12-20; in `v1.7.2`–`v1.7.8` `fca7c1d02a` uses `.start_size(egui::vec2(384.0, 480.0))` while keeping `CHIP_POPUP_SIZE` and `centered_size(` absent), and `workspace_full_reset` (2026-12-24; `05845a4149` / upstream `#29811`); `quick_selection_badge` was retired on 2026-12-28 (upstream `#28278` converged `cursor_policy.rs` to 0 functional diff; `quick_selection_brush_badge` remains active).

---

## 4. Merge Policy

- During `upstream/main` merges, keep all 12 MCP fork markers listed above (26 markers total across `photocraft`) intact and preserve `position: "aboveClipGroup"` in `new_layer.rs` / `layer_menu.rs`, `SEARCH_KEYWORDS` additions in `registry.rs`, `closeGaps` wiring in `algo/src/{selection,paint}.rs`, `selection_cmds.rs`, `paint_cmds.rs`, and `steps_layer.rs`, and the selection result summary (`selection_area` / `selection_summary` / `selection_delta` / `active_selection_delta` and `selectionArea` in `inspect.rs`; `selection_result` in `selection_cmds.rs`; `active_selection_delta` in `select_menu.rs`).
- If upstream extends `layer.new.layer`, `select.magicWand`, or `paint.bucket` `params` strings, merge both options cleanly so `param_schema` round-trip and `no_registry_range_is_left_as_prose` continue to pass without touching upstream defaults or assertions.

---

## 5. Measured Verification (`v1.7.8` / `506ed515e5`; `v1.7.7` / `0fd398f87f`; `v1.7.6` / `f66bbdc85a`; `v1.7.5` / `669271e9cf`; `v1.7.4` / `05845a4149`; full merge `v1.7.3` / `24eb6281be`; baseline `9a7b90cf10`)

> Current round (`2026-12-30`, `v1.7.8` / `506ed515e5` merging upstream `e3a4bb5436` at `c48fd70863` with `craft-libs v1.4.2` / `d07d6f8530`): `craftlibs_all` exit 0 (`217` / `10,278 + 191` / clippy `0` / `40,506 (16 slow, 85 skipped)`; `133.67s / 1,099.31s / 679.32s / 5,978.01s`); `photocraft_all` `20261230-081819-photocraft_all-b73e86` at `506ed515e5` exit 0 (`9,906.53s`: gates `818.21s`, targeted `9,158 + 3 + 748 + 1` in `670.70s`, workspace `39,146 (1 slow, 1 flaky, 103 skipped), 0 failed` in `3,527.05s`, panic_hunt `8` in `169.63s`, corpus `4,250` in `2,190.27s`, build_release `2,529.65s`); CLI `0.26.0 (dev build, 506ed515e)`, `photocraft_cleanup` 4/4 products match backup (`0` leftovers, `D: free 278.06 GB`), `photocraft_sync_mcp` (`v2.26.3` at release time; `v2.27.1` current) sha256 `25A457BDD4D77E63`, `tools=20`, `fork_e2e` 5/5 OK, `C:\Program Files\PhotoCraft` deploy OK. Previous round (`2026-12-28`, `v1.7.7` / `0fd398f87f` merging upstream `a1423ee5cd` at `4794b5d6ad` with `craft-libs v1.4.1` / `12413c88fc`): `craftlibs_all` exit 0 (`177` / `9,676 + 182` / clippy `0` / `38,344 (85 skipped)`; `61.89s / 1,498.01s / 617.34s / 6,384.40s`); `photocraft_all` `20261228-132046-photocraft_all-9be0ae` at `0fd398f87f` exit 0 (gates `1,198.12s`, targeted `8,511 (1 slow, 12 skipped) + 3 + 723` in `1,062.44s`, workspace `37,314 (1 slow), 102 skipped, 0 failed` in `3,574.85s`, panic_hunt `8` in `166.70s`, corpus `4,187 (31 ignored)` in `2,054.83s`, build_release `2,425.69s`); CLI `0.24.6 (dev build, 0fd398f87)`, `photocraft_cleanup` 4/4 products match backup (`0` leftovers, `D: free 293.66 GB`), `photocraft_sync_mcp` (`v2.26.2`) sha256 `51FCB567F06F165E`, `tools=20`, `fork_e2e` 5/5 OK, `C:\Program Files\PhotoCraft` deploy OK. Previous round (`2026-12-26`, `v1.7.6` / `f66bbdc85a` merging upstream `3f0f2be1e4` at `af2e68bfda` with `craft-libs v1.4.0` / `d9ca93445f`): `craftlibs_all` `20261226-121915-craftlibs_all-7c5c1c` exit 0 (`157` / `9,131 (4 skipped) + 179` / clippy `0` / `36,555 (8 slow, 85 skipped)`; `59.09s / 409.33s / 12.92s / 2,330.37s`); `photocraft_all` at `f66bbdc85a` exit 0 (gates `168.61s`, targeted `7,699 (1 slow, 12 skipped) + 3 + 788` in `470.96s`, workspace `35,571 (1 slow, 2 flaky), 102 skipped` in `3,722.70s`, panic_hunt `8` in `195.11s`, corpus `4,076 (31 ignored)` in `2,123.63s`, build_release `29.94s` inc / `3,097.93s` clean); CLI `0.24.6 (dev build, f66bbdc85)`, `photocraft_cleanup` 4/4 products match backup (`0` leftovers, `D: free 300.38 GB`), `photocraft_sync_mcp` (`v2.22.1`) sha256 `31E6D32DB1A553D2`, `tools=20`, `fork_e2e` 5/5 OK. Previous round (`2026-12-25`, `v1.7.5` / `669271e9cf` merging upstream `8514f6e448` at `2a9fc533f6` with `craft-libs v1.3.9` / `4a1ac23d32`): `craftlibs_all` `20261224-173017-craftlibs_all-9c89e9` exit 0 (`115 (1 slow)` / `8,611 (4 skipped) + 179` / clippy `0` / `34,919 (9 slow, 85 skipped)`; `86.18s / 1,025.78s / 55.75s / 3,826.40s`); `photocraft_all` at `669271e9cf` exit 0 (gates `422.92s`, targeted `6,959 (1 slow, 12 skipped) + 3 + 679` in `490.23s`, workspace `32,238 (1 slow, 1 flaky), 102 skipped` in `3,933.03s`, panic_hunt `8` in `216.36s`, corpus `3,838 (31 ignored)` in `1,042.36s`, build_release `2,470.63s`); CLI `0.24.6 (dev build, 669271e9c)`, `photocraft_cleanup` 4/4 products match backup (`0` leftovers, `D: free 272.36 GB`), `photocraft_sync_mcp` (`v2.17.0`) sha256 `0BAF9CA773798395`, `tools=20`, `fork_e2e` 5/5 OK. Previous round (`2026-12-24`, `v1.7.4` / `05845a4149` built on full merge `v1.7.3` / `24eb6281be` and `craft-libs v1.3.8` / `620122c825`): `craftlibs_all` `20261223-203806-craftlibs_all-79557a` exit 0 (`115 (1 slow)` / `8,388 (3 skipped) + 179` / clippy `0` / `34,384 (16 slow, 84 skipped)`; `134.70s / 1,854.05s / 401.98s / 6,219.74s`); `photocraft_all` `20261224-063535-photocraft_all-a38ca5` at `24eb6281be` exit 0 (gates `466.26s`, targeted `6,815 + 3 + 635` in `630.69s`, workspace `31,741` in `2,812.80s`, panic_hunt `8` in `115.01s`, corpus `3,788` in `1,751.50s`, build_release `2,529.18s`); `v1.7.4` (`05845a4149`): `photocraft_gates` exit 0 (9 steps), `cargo fmt --check` exit 0, `clippy -p photocraft-ui-egui --all-targets -- -D warnings` exit 0, targeted `ui-egui` suite `117 passed, 0 failed` (`20261224-092929-custom_cargo-acff21`), CLI `0.24.6 (dev build, 05845a414)`, `photocraft_cleanup` 4/4 products match backup (`0` leftovers, `D: free 313.92 GB`), `photocraft_sync_mcp` (`v2.16.1`) sha256 `71D88EDDB54CB820`, `tools=20`, `fork_e2e` 5/5 OK. Previous round (`2026-12-22`, `v1.7.2` / `0655a83089`): `craftlibs_all` `20261222-053023-craftlibs_all-813e19` exit 0 (`114` / `7,936 + 178` / clippy `0` / `33,373`; `61.08s / 910.77s / 168.59s / 3013.12s`); `photocraft_all` `20261222-064147-photocraft_all-c65edd` exit 0 (gates `2279.66s`, targeted `6,656 + 3 + 595` in `2455.37s`, workspace `30,783` in `5713.92s`, panic_hunt `8` in `350.73s`, corpus `3,712` in `2103.81s`, build_release `2497.44s`, CLI `0.24.6 (dev build, 0655a8308)`, `photocraft_cleanup` 4/4 products match backup, `photocraft_sync_mcp` sha256 `73068561934b6fc4`, `tools=20`, `fork_e2e` 5/5 OK with `--automation-read-root`/`--automation-write-root`). Previous round (`2026-12-20`, `v1.7.1` / `8aa943225e`): `craftlibs_all` `20261220-021149-craftlibs_all-572193` exit 0 (`113` / `7,753 + 174` / clippy `0` / `32,939`); `photocraft_all` `20261220-070941-photocraft_all-04bb81` exit 0 (gates `353.53s`, targeted `6,483 + 3 + 567`, workspace `30,179`, panic_hunt `8`, corpus `3,696`, build_release `5,136.41s`, CLI `0.24.6 (dev build, 8aa943225)`). The rows below are the earlier round's measurements and are kept as recorded.

Latest integrated verification (`photocraft v1.6.9` + the 2026-12-18 font cleanup, `fd4eefc602`; `craft-libs v1.3.4` + font-name cleanup, `f59cd08e953a`; `photocraft_sync` MCP `v2.8.1` enforcing autonomous zero-`ask_question` execution; the rows are the jobs of the round ledger: `craftlibs_*` 20261218-202529-craftlibs_all-d1d548, `photocraft_*` the 2026-12-18/19 jobs, corpus re-run 20261219-041824-custom_cargo-d18ce9):

| Check | Result (`v1.6.9` / `fd4eefc602`) |
|---|---|
| `photocraft_gates` (`craftlibs status`, `fmt`, `check --workspace --all-targets`, `clippy -D warnings`, `layers`, `panel-commands`, `wasm`, `parity`, `ci lint`; `egui-fork` runs inside `ci lint`) | exit 0 (`2,114.47s`) |
| `photocraft_targeted_tests` (`engine-core` + `ui-egui` + `algo`/`engine-paint`/`automation::command_list_filters`) | **6,179 (10 slow, 12 skipped) + 3 + 489 passed / 0 failed** (`1,480.25s`) |
| `photocraft_workspace_tests` | **28,805 passed (10 slow, 1 flaky) / 101 skipped / 0 failed** (`6,430.77s`; the flaky is `gpu_tests::full_res_preview::compositor_chunks_keep_their_columns`, passed on retry) |
| `photocraft_panic_hunt` | **8 passed / 0 failed** (`153.27s`) |
| `photocraft_test_corpus` | exit 0, `0` failed; 7 test binaries: `1 + 38 + 1,583 (9 ignored) + 2 (8 ignored) + 320 + 859 (2 ignored) + 795 (11 ignored)` = **3,598 passed, 0 failed, 30 ignored** (re-run at `8e9495513d`, job `20261219-041824-custom_cargo-d18ce9`, `1,372.64s`; the 00:07 run at `fd4eefc602` took `1,714.49s`) |
| `photocraft_build_release` + §6b MCP sync | exit 0 (`2,262.90s`), CLI `0.24.6 (dev build, fd4eefc60)`, 4/4 backup match, installed `~/.cargo/bin/photocraft-cli.exe` sha256 `047630f0a550b892` (`updated=True`), `tools=20`, `fork_e2e` OK, smoke `EXITED: 0` |

Product files (`fd4eefc602`, `v1.6.9` + the cleanup):
- `photocraft.exe` `382,364,160 B` (`06C86585E51A8D83`)
- `photocraft.pdb` `25,882,624 B` (`AE5F33941E7D26B2`)
- `photocraft-cli.exe` `162,031,104 B` (`047630F0A550B892`)
- `photocraft_cli.pdb` `13,070,336 B` (`D7AB369DEF3C5595`)

Initial baseline (`9a7b90cf10`) verification: `photocraft_gates` exit 0 (`2,472.74s`), targeted unit/MCP pack **411 passed / 0 failed** (`462.14s`), `photocraft_targeted_tests` **5,171 + 341 passed**, `photocraft_workspace_tests` **24,420 passed**, `photocraft_panic_hunt` **8 passed**, `photocraft_test_corpus` **3,305 passed**, and direct stdio JSON-RPC E2E check (`photocraft-cli.exe` `548183A50B02380A` / `F7F372B7087ABBD3`, `E2E_VERIFICATION_ALL_OK`).

Selection observability verification (`6cf5bfe25c`, 2026-12-16): `cargo check -p photocraft-engine-core --all-targets` exit 0; `cargo test -p photocraft-engine-core --lib selection_commands_report_bounds_area_and_delta` 1 passed; `cargo test -p photocraft-engine-core --lib cmd::selection_cmds::tests` 40 passed / 0 failed; `cargo clippy -p photocraft-engine-core --all-targets -- -D warnings` exit 0. The full `photocraft_*` suites were not re-run for this commit. The five-check `fork_e2e` suite (including the selection observability check) has not yet been run against a CLI rebuilt from `6cf5bfe25c`: the currently built CLI is the `v1.6.8` build `c38a9a42f`, against which the new check stops with `selection commands do not report selectionArea` (expected).
