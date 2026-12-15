# PhotoCraft Control MCP Improvement Plan

## Overview

An end-to-end image-editing task (recolouring a 1024x1024 line-art rabbit yellow) was driven exclusively through the PhotoCraft control MCP: `photocraft-cli.exe mcp --headless` (stdio JSON-RPC, `serverInfo` `photocraft 0.24.6`, 20 tools; read roots `D:\USERFILES\PhotoCraft-Output` and `D:\USERFILES`, write root `D:\USERFILES\PhotoCraft-Output`).

Tools exercised: `doc_open`, `doc_inspect`, `session_list`, `command_run`, `command_batch`, `doc_export`, `doc_save`, with the engine commands `select.magicWand`, `select.rect`, `select.inverse`, `select.deselect`, `layer.new.layer`, `edit.fill`, `document.sampleColor`.

The task succeeded (uniform yellow fill via an inverse-background selection and a Multiply fill layer; eye whites and the three speech-bubble circles preserved). Six concrete gaps and friction points were observed along the way, plus one harness-level note that is not a control-MCP defect. Each item below records the observed behaviour, the root cause, a concrete remediation plan, and the tests it owes.

---

## Priority Matrix

| # | Area | Impact | Effort | Status | Target Files / Modules |
|---|---|---|---|---|---|
| 1 | Selection observability: selection area / delta / optional mask preview | High | Medium | **Implemented (`6cf5bfe25c`)** | `crates/engine-core/src/inspect.rs`, `crates/engine-core/src/cmd/selection_cmds.rs`, `crates/engine-core/src/cmd/table/core/select_menu.rs` (`document.inspect` carries `selectionArea`) |
| 2 | Transparent-layer sampling trap: warn when the Magic Wand samples an empty layer | High | Low | Planned | `crates/automation/src/server.rs`, `crates/engine-core/src/cmd/selection_cmds.rs`, `crates/algo/src/selection.rs` |
| 3 | Document `closeGaps` seed-relocation behaviour in the `command_list` params text | Medium | Low | Planned | `crates/engine-core/src/cmd/selection_cmds.rs` (params doc), `crates/engine-paint/src/cmd/paint_cmds.rs` (params doc), `md/mcp-fork-enhancements.md` |
| 4 | Document the `tolerance` reference colour (clicked pixel / Sample Size average) | Medium | Low | Planned | `crates/engine-core/src/cmd/selection_cmds.rs` (params doc), `crates/engine-paint/src/cmd/paint_cmds.rs` (params doc) |
| 5 | `doc_export` / `doc_save`: return the resolved absolute path and overwrite flag | Low-Medium | Low | Planned | `crates/automation/src/server.rs`, `crates/automation/src/workspace.rs` |
| 6 | Lighter `doc_inspect` / `command_batch` payloads (summary and compact options) | Low-Medium | Low | Planned | `crates/automation/src/server.rs`, `crates/engine-core/src/inspect.rs` |
| 7 | Edit-result telemetry: report affected pixels / bounds from `edit.fill` | Low-Medium | Low | Planned | `crates/automation/src/server.rs`, `crates/engine-paint/src/cmd/fill_cmds.rs`, `crates/engine-paint/src/cmd/paint_cmds.rs` |

---

## 1. Selection Observability

### Observed Behavior

- `command_run` `select.magicWand` returns `{"selected": true}` only. Nothing in the result says where the selection is, how large it is, or whether an `add` really added anything.
- The only view of the selection is `doc_inspect` -> `selectionBounds` (`crates/engine-core/src/inspect.rs:55`), which is a bounding box only: `[x0, y0, width, height]`. It cannot distinguish a full mask from a sparse one with the same bounds.
- In the session, over 100 seeded `select.magicWand` `mode: "add"` steps ran through `command_batch`; every step returned `{"selected": true}`, yet most contributed nothing detectable to the selection (bounds moved only 1-2 px while meant to cover large white pockets). Whether a step had any effect could only be determined by exporting a PNG and pixel-diffing it outside the MCP.
- `select.inverse` likewise returns `null`; the only confirmation that the inverse had the intended silhouette bounds `[171, 53, 677, 945]` was a separate `doc_inspect` call.

### Root Cause

The selection lives in the engine (`doc.selection`), but neither the select-command results nor the inspect document JSON carry a coverage/area number; `selectionBounds` is the only scalar derived from the mask. There is no lightweight way for an agent to verify a selection between steps, so the feedback loop degrades to "export and measure pixels".

### Improvement Plan

1. Add a selection summary to the document inspect JSON (keep `selectionBounds` unchanged):
   - `selectionArea`: integer count of selected pixels (coverage >= 0.5), and optionally `selectionCoverage`: sum of the grayscale coverage mask.
   - `selectionBounds` stays as today for compatibility.
2. Return the same summary from every selection command result, e.g. `select.magicWand`, `select.rect`, `select.inverse` -> `{"selected": true, "selectionBounds": [...], "selectionArea": N, "deltaArea": D}` where `deltaArea` is the change this call made (negative for subtract, 0 for a no-op add).
3. Optional lightweight mask preview: a `render_preview` parameter (or `doc_inspect` flag) that renders the selection mask as a small PNG / base64 overlay so an agent can check a selection without exporting the whole document.
4. Document the fields in `command_list` (selection command params docs) and in `md/mcp-fork-enhancements.md`.

### Tests

- Unit: a wand `add` of the same region twice yields `deltaArea == 0` on the second call; an `add` of a distinct pocket yields `deltaArea > 0`.
- Unit: `selectionArea` equals the number of mask cells >= 0.5 and stays consistent across `select.inverse` (complement on the canvas area).
- Regression: existing `selectionBounds` assertions are unchanged.

### Implemented Solution (commit `6cf5bfe25c`, 2026-12-16)

- `inspect.rs` adds `selection_area`, `selection_summary`, `selection_delta` and `active_selection_delta`; `document.inspect` now carries `selectionArea` next to `selectionBounds`.
- Selection command results carry `selectionBounds`, `selectionArea` and `deltaArea`: `select.magicWand`, `select.colorRange`, `select.similar`, `select.grow`, the `select.modify.*` commands and polygon selections through `selection_result` (`selection_cmds.rs`); `select.all`, `select.deselect`, `select.inverse` and `select.rect` return the same summary object (`select_menu.rs`).
- Guarding test `selection_commands_report_bounds_area_and_delta` (`selection_cmds/tests.rs`) covers rect area and delta, a no-op add, `document.inspect` `selectionArea`, magic-wand area and delta, inverse and deselect.
- Verified: `cargo check -p photocraft-engine-core --all-targets` exit 0; the new test 1 passed; `cmd::selection_cmds::tests` 40 passed / 0 failed; `cargo clippy -p photocraft-engine-core --all-targets -- -D warnings` exit 0. The full `photocraft_*` suites were not re-run. The optional mask preview and the `command_list` params text note remain open.

---

## 2. Transparent-Layer Sampling Trap (`sampleAllLayers: false`)

### Observed Behavior

- After `layer.new.layer` created a new layer ("Yellow Fur", empty and therefore active), `select.magicWand` with the default settings (no `sampleAllLayers`, i.e. `false`) returned `{"selected": true}` and `selectionBounds` `[0, 0, 1024, 1024]` - the whole canvas.
- Reproduced from the same seed `(586, 167)` with `tolerance` 20, 12 and 4 (`contiguous: true`, `closeGaps: 6`, `antiAlias: false`): all three selected the full canvas.
- The identical call with `sampleAllLayers: true` selected the intended ear region `[517, 62, 123, 196]`.
- The full-canvas result is indistinguishable from a legitimate large selection: no warning, no sampling-source information. In the session this was first misread as a tolerance/`closeGaps` leak.

### Root Cause

This is the documented Photoshop default: the Magic Wand samples the active layer unless "Sample All Layers" is on. A freshly created layer is fully transparent, so every pixel is "similar" and the whole canvas is selected. The MCP result carries no hint that the sampled source was an empty layer.

### Improvement Plan

1. Include the sampled source in the result, e.g. `"sampled": "activeLayer" | "composite"` (and the sampled layer id/name when it is a layer).
2. Emit a warning when the sampled source is fully transparent or the selection covers the whole canvas, e.g. `"warning": "magic wand sampled the active layer, which is completely transparent; the entire layer was selected. Set sampleAllLayers: true to sample the composite."` - put the text in a `warning` field rather than failing.
3. Add the same caution to the `select.magicWand` params doc text (`crates/engine-core/src/cmd/selection_cmds.rs:984`) next to `sampleAllLayers`.
4. Apply the same sampled-source reporting to `paint.bucket` (`sampleAllLayers` is shared semantics).

### Tests

- Automation/engine test: wand on an empty active layer with defaults -> full-canvas selection plus warning; same call with `sampleAllLayers: true` -> intended bounds, no warning.
- Docs: params text contains the sampling-source note (schema/doc snapshot test).

---

## 3. `closeGaps` Seed Relocation Is Missing from the `command_list` Params Text

### Observed Behavior

- Background layer active. `select.magicWand` with `{"x": 320, "y": 559, "tolerance": 20, "contiguous": true, "closeGaps": 6, "antiAlias": false}` (a pixel in the left-arm pocket) returned `selectionBounds` `[310, 115, 531, 875]` - identical to the main body selection from `(450, 760)` - instead of selecting the arm.
- The behaviour is documented in `md/mcp-fork-enhancements.md` section 2.3 (`seed_open_interior`: a seed inside the closed-barrier band walks up to `r` safe-8 steps to reach an open interior; pockets smaller than about `2r` are returned as a pocket), with `r = closeGaps.div_ceil(2)`.
- The MCP-facing documentation that clients actually see - the `params` string returned by `command_list` for `select.magicWand` (`crates/engine-core/src/cmd/selection_cmds.rs:984`) and `paint.bucket` (`crates/engine-paint/src/cmd/paint_cmds.rs:574`) - only says: `bridge line-art gaps up to this many pixels when contiguous is true`. It does not mention seed relocation, the pocket rule, or the radius formula.

### Root Cause

The fork's `closeGaps` explanation was added to the md specification but not to the command parameter docs that `command_list` exposes. An agent choosing a seed near an outline cannot predict which region a click selects.

### Improvement Plan

1. Extend the `closeGaps` prose in both `params` strings, e.g.:
   `closeGaps: 0..=32=0 (bridge line-art gaps up to this many pixels when contiguous is true; barrier radius r = ceil(closeGaps/2): a seed within r px of a line moves up to r steps to the nearest open interior, and a pocket smaller than 2r is returned as that pocket - so a click near a line can select the neighbouring enclosed area)`
2. Optional: return `"seedMoved": true|false` and the resolved seed point in the `select.magicWand` / `paint.bucket` result when `closeGaps > 0`.
3. Keep `md/mcp-fork-enhancements.md` section 2.3 in sync (same wording).

### Tests

- Engine test: with `closeGaps > 0` and a seed inside the barrier band near a large body, the returned region equals the neighbouring open interior (regression lock for the relocation rule).
- Doc/schema test: the `params` text for both commands contains the relocation sentence.

---

## 4. `tolerance` Reference Colour Is Not Documented

### Observed Behavior

- Clicking an anti-aliased edge pixel `(622, 58)` whose colour is `(247, 240, 246)` produced only a tiny sliver at the ear top: `selectionBounds` stretched to `y0 = 58` but the yellow fill afterwards showed almost the whole ear still white.
- Clicking a pure-white pixel `(586, 167)` with the same parameters (`tolerance: 20`, `closeGaps: 6`) selected the whole ear interior (`[517, 62, 123, 196]`).
- All 113 auto-generated "add" seeds picked as a component's first scan pixel were AA-edge pixels; most failed to add anything. Re-seeding with pure white pixels worked.

### Root Cause

Tolerance is measured against the clicked pixel's colour (the `WandMatch.reference` average when `sampleSize > 1`), so clicking a slightly off-white AA pixel shifts the match window. The `params` text lists `tolerance: 0..255=32` without stating the reference or the AA-edge consequence.

### Improvement Plan

1. State the reference in the `select.magicWand` params text: `tolerance compares against the clicked pixel's colour (or the Sample Size square's average when sampleSize > 1); clicking an anti-aliased edge pixel shifts the reference - prefer a pure interior colour for a representative selection`.
2. Add the equivalent note for `paint.bucket` (`tolerance` has the same reference semantics there).
3. Optional: include the sampled reference colour (e.g. `"reference": [r, g, b]`) in the command result so a caller can see what was compared against.

### Tests

- Engine test: wand on a white interior pixel vs. a neighbouring light-grey AA pixel with the same tolerance yields different regions (documents the rule).
- Doc/schema test: the params string contains the reference sentence.

---

## 5. Return the Resolved Output Path from `doc_export` / `doc_save`

### Observed Behavior

- `doc_export` with `{"path": "rabbit_yellow.png"}` returned `{"path": "rabbit_yellow.png", "warnings": ["2 layer(s) flattened; ..."]}`. The resolved destination was the write root (`D:\USERFILES\PhotoCraft-Output\rabbit_yellow.png`), which the response never states.
- Because both the workspace and the write root exist on the same machine, the caller had to probe candidate directories to find the file.
- Re-running the same export to the same relative path overwrote the earlier file silently; the response did not say whether an existing file was replaced.

### Root Cause

The server resolves a relative path against the configured automation write root and echoes the caller's relative string back, without the resolved path or an overwrite indicator.

### Improvement Plan

1. Return the resolved absolute path in `doc_export` / `doc_save` results: e.g. `{"path": "...", "resolvedPath": "D:\\USERFILES\\PhotoCraft-Output\\rabbit_yellow.png", "overwritten": true|false, "format": "png", ...}`.
2. Consider rejecting or flagging overwrites when the target exists and the caller did not opt in (at minimum report `overwritten: true`).
3. Keep the returned `path` for compatibility; add the new fields.

### Tests

- Relative path resolves beneath the configured write root and `resolvedPath` equals the real file path (canonicalised).
- Second export to the same path returns `overwritten: true`.

---

## 6. Lighter `doc_inspect` and `command_batch` Payloads

### Observed Behavior

- After roughly 170 `select.magicWand` steps, `doc_inspect` returned a growing document JSON whose `history` array contained about 50 consecutive `"Magic Wand"` entries, plus `channels`, `measurement`, `symmetry`, `layerComps`, etc. Reading one number (`selectionBounds`) required accepting the whole payload on every check.
- `command_batch` with 56 steps returned `{"completed": 56, "failed": 0, "results": [{"ok": true, "result": {"selected": true}} x 56]}` - a large repeated array for a batch whose per-step outcomes are uniform.
- `edit.fill` returns `{"contents": "color"}` only (whether it changed pixels, or how many, is not reported; see item 7).

### Root Cause

The inspect document JSON is a full debug view; there is no concise projection. `command_batch` returns the full per-step result objects unconditionally.

### Improvement Plan

1. Add projection options to `doc_inspect` (optional fields, defaults unchanged): e.g. `fields: ["selectionBounds", "selectionArea"]` or `summary: true` returning name/size/layers summary/selection summary without `history`; or `maxHistory`.
2. Add `compact: true` to `command_batch` returning `{completed, failed, failedIndices: [...], errors: [...]}` without repeating identical success results.
3. Shorten or collapse consecutive identical history labels only in the summary view; keep the full list for full inspect.

### Tests

- `doc_inspect` with the summary projection returns the selection summary fields and omits `history`.
- `command_batch` `compact: true` returns counts and the failing step index/error for a failing batch and no `results` array.

---

## 7. Edit-Result Telemetry (`edit.fill` and Similar)

### Observed Behavior

- `edit.fill` returned `{"contents": "color"}` only. There was no indication of how many pixels were filled, whether the selection was empty, or the changed bounds.
- Verifying that a fill landed where intended required exporting a PNG and diffing pixels externally (`changed == yellow px` check).

### Root Cause

Edit commands return a symbolic echo of the command rather than a measured result; the engine already knows the selection/region and computes the fill.

### Improvement Plan

1. Return measured fields from `edit.fill`, e.g. `{"filledPixels": N, "bounds": [x, y, w, h], "mode": "..."}` (or at least the filled pixel count).
2. Where cheap, do the same for other region-writing commands (`paint.bucket` already reports `filled: bool`; extending it with `filledPixels` is natural).
3. Document the fields in the command params/result documentation.

### Tests

- `edit.fill` over a rectangle selection returns `filledPixels` equal to the selected pixel count; an empty selection reports 0.

---

## Related Observation Outside the Control MCP (AutoClaw harness)

Listed for awareness only; this is not a PhotoCraft control-MCP defect.

- Driving the MCP through AutoClaw's `tool_invoke` connection: an absolute path outside the workspace (`D:\USERFILES\MyDocuments\...`) was rejected by the harness before reaching the MCP (`Path ... is outside the workspace D:\USERFILES\GitHub`), even though the MCP's own `--automation-read-root` included `D:\USERFILES`. The workaround was copying the source into the workspace first.
- By contrast, a relative `doc_export` path (`rabbit_yellow.png`) passed the harness and was resolved by the MCP against its write root outside the workspace. The harness guard accepts relative paths that the MCP resolves outside the workspace while rejecting equivalent absolute paths - an inconsistency in the harness-facing guard rather than in the MCP.

---

## Verified Sound During the Same Session

These worked as documented and should be preserved by any change above:

- `select.magicWand` with `tolerance: 20`, `closeGaps: 6` on the body interior stayed sealed (bounds `[310, 115, 531, 875]`, no leak into the background).
- `select.inverse` over a background selection (`magicWand` from `(5, 5)`, `closeGaps: 4`) gave the silhouette bounds `[171, 53, 677, 945]`; `select.rect` subtract removed the three speech-bubble circles; `magicWand` subtract at eye-white seeds preserved the eye whites.
- `layer.new.layer` with `mode: "Multiply"` plus `edit.fill` produced a uniform yellow fill with the line art intact; `select.deselect` returned `null`.
- `doc_export` warned that the two layers were flattened; `doc_save` to `.pcraft` succeeded with no warnings and preserved the layers.
- `command_batch` executed 50+ steps per call reliably within one tool call.
