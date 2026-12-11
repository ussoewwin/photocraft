# 01 — craft-libs: the upstream merge (`7308f0f600` → `0b16064e66`)

## The range

| fact | value |
|---|---|
| fork base | `7308f0f600` (craft-libs v1.2.7) |
| upstream tip merged | `112cb2c596` |
| last round's frozen upstream tip | `775747491d` |
| upstream range | `775747491d..112cb2c596` |
| commits | **205** total, **105** non-merge, **100** merge |
| files | **156** |
| lines | `+5,259 / -458` |
| merge commit | `0b16064e66` (first parent `7308f0f600`, second `112cb2c596`) |

The merge was made with `git merge --no-edit upstream/main` and committed as `ussoewwin <136552381+ussoewwin@users.noreply.github.com>`. The merge commit's own shortstat against its first parent is the same 156 files, `+5,259 / -458`: the fork side carried no changes of its own into the merge besides the resolution below.

## What upstream brought

The 105 non-merge commits are listed one per line in [03 — upstream inventory](2026-12-11-merge-code-03-upstream-inventory.md). The areas that touch the fork most:

- **Print / Windows GDI.** `c9f6310994` lets a Windows print job take the GDI raster route, chosen before the job is sent; `be2e7e1eb0` moves `winprint` to `ec999443` with the GDI PDF printer. This is the same `winprint` the fork's print tests exercise; nothing in `crates/print` needed a fork-side change.
- **winit and egui pins.** `cc975aa3af` updates winit for menu key release events and `fd9dda9600` moves egui for immediate viewport repaint fixes. Their revs are what `crates/craft/src/egui_fork.rs` and the workspace `[patch.crates-io]` now name (`egui` `c81dc5608eb54a4c3ab3894ac1bc4401a1c1befe`, winit `e5ef8d206d4534296b198ea1299011910e785874`).
- **prproj.** `b79fb1647d` reads colour labels of panel items and clips and prefers `FilePath` before `ActualMediaFilePath`; `719b066701` applies sequence panel labels after the clips are built; `010b8d1464` narrows which panel entries share a label (only non-subclip entries with one media path); `d0096d420f` records the fallback and the shared-item key in the format notes.
- **docx / wordmodel.** `412662cb8e` round-trips tracked table row and cell revisions; `380f2e8391`, `bdb53f5fb8`, `bc04f01ed4` settle which paragraph style counts as the default; `23aa0298d6` keeps a list's restart flag across a section break; `649f6d77aa` keeps a note with a custom mark free of an automatic number on a second save; `c7c0f333b0` keeps a symbol's font at a hyphen code.
- **Draw / pen.** The bezier and curvature-mode work in `crates/draw/src/ui/pen/*` and the symmetry menu, with `crates/draw/tests/it/{bezier,pen,paint_bar}.rs` following it.
- **Theme, pages, UI contract.** `beb208e697` gives VectorCraft's Classic themes selected field text at 55% accent; `e5a442153f` keeps Fit Page and Fit Height to one whole page; `0c8f6cbd92` / `b03f3a1cda` preserve restored picker values and native colours; the lazy viewport and key-routing work in `crates/ui-contract/src/{contract,runtime}/**` with its integration tests.
- **Format readers.** `bb0a14d028` (DWG table cell heights from a 2010+ DWG reach the DXF), `51e09b50df` / `44de3e8b28` (ELF dynamic tag names), the Mach-O and TGA test work, and `7a2fecb2f8` (HTTP attachment paths stay case-sensitive in `craft-mime`).

## The one conflict

`crates/color-transform/src/space.rs` — the test helper `close`. The fork had taken upstream/next's earlier spelling of the loop:

```rust
for (i, row) in a.0.iter().enumerate() {
    for (j, cell) in row.iter().enumerate() {
        assert!((cell - b[i][j]).abs() < tol, "[{i}][{j}] {} vs {}", cell, b[i][j]);
```

Upstream's `8d5b409655` ("color-transform: the `close` helper iterates the matrix, not indices") renamed the binding to `v` in the same shape. The fork carried no behaviour of its own in this helper, so the resolution takes upstream's text, which is what a reader of upstream's tree will see:

```rust
for (i, row) in a.0.iter().enumerate() {
    for (j, v) in row.iter().enumerate() {
        assert!((v - b[i][j]).abs() < tol, "[{i}][{j}] {} vs {}", v, b[i][j]);
```

No fork capability lives in this file; the resolution does not change any assertion, tolerance or matrix.

## The mechanical two-sided audit (§3.8)

`run_mechanical_merge_audit(craft-libs, 7308f0f600, upstream/main)` returned:

```json
{"ok": true, "merge_base": "775747491d69", "dropped_upstream_count": 0, "dropped_upstream": [], "lost_fork_count": 0, "lost_fork": []}
```

Every upstream line the merge base held is in the result, and every fork line the base held is in the result. Photocraft's own `crates/tablet` is gone; the pen reader is craft-libs' `crates/tablet` crate (package `craft-tablet`), which this merge does not touch.

## The suites

Recorded in `round-ledger.json` at `0b16064e66`:

| stage | result | elapsed |
|---|---|---|
| `craftlibs_design_lint` | **103 passed** | 75.8 s |
| `craftlibs_fork_tests` | **6,158 passed / 2 skipped** | 485.3 s |
| `craftlibs_clippy` | exit 0 | 12.7 s |
| `craftlibs_workspace_tests` | **28,741 passed / 79 skipped** | 2,402.9 s |

The same four stages had already passed in the round's own `craftlibs_all` pipeline, which finished `EXIT=0` after
4,961.98 s (235.29 / 831.25 / 353.31 / 3,541.22 s); the later run is what the ledger carries. The fork's own markers are inside these numbers: the Space activation tests, the font-manager kana sample, `Select::with_space_activation`, and the audio/atomic/print adaptations are part of the fork pack and the workspace run.
