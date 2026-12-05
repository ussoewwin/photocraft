# 2026-12-05 v1.5.6 Upstream Inventory

## Upstream `photocraft`

| Item | Value |
|---|---|
| Range | `48be1a73a0..f70dc2b6f6` |
| Commits | 133 |
| Merge commit | `c2edfabefbdd` |
| Diff | 110 files changed, 4028 insertions(+), 436 deletions(-) |
| Menu wiring | `671 / 671` live (`100.0%`) |

## Upstream `craft-libs`

| Item | Value |
|---|---|
| Range | `adcd6b76c1..d056a1a1f9` |
| Commits | 21 |
| Merge result | `bd781e62f8169adc246e1435bd191f60b6f0de2f` |
| Diff | 17 files changed, 616 insertions(+), 88 deletions(-) |
| Cross-repo `pub` API files changed | 15 |

Cross-repo API files (from `craft-libs` upstream `<cl_merge>^1..<cl_merge>^2`):

- `crates/behavior/src/geometry/snap.rs`
- `crates/font-manager/src/picker.rs`
- `crates/font-manager/src/picker/rank.rs`
- `crates/print/src/lib.rs`
- `crates/print/src/windows.rs`
- `crates/ui-canvas/src/canvas/tool.rs`
- `crates/ui-canvas/src/canvas_controls/smart_guides/mod.rs`
- `crates/ui-contract/src/runtime/egui/text_ink.rs`

## Files kept from the fork (differing from both parents, 14)

`Cargo.lock`, `Cargo.toml`, `README.md`, `crates/engine/src/install/command_ids.txt`,
`crates/engine/tests/it/main.rs`, `crates/ui-egui/src/app.rs`, `crates/ui-egui/src/canvas.rs`,
`crates/ui-egui/src/canvas/canvas_tool_menu.rs`, `crates/ui-egui/src/canvas/cursor_policy.rs`,
`crates/ui-egui/src/canvas/paint_tool.rs`, `crates/ui-egui/src/lib.rs`,
`crates/ui-egui/src/menus/bar.rs`, `crates/ui-egui/src/prefs/prefs_ui/tests.rs`,
`crates/ui-egui/src/tools/retouch_ui/bar/heal.rs`

## Upstream-changed files touched by a post-merge repair (1)

`crates/io/tests/it/psd_import_file.rs` - repaired in `5a9eb99bb5` by restoring upstream's content,
so upstream's evolution is not reverted.

## Pinned revisions

| Dependency | Revision | Source |
|---|---|---|
| `craft-libs` | `bd781e62f8169adc246e1435bd191f60b6f0de2f` | `ussoewwin/craft-libs` |
| `egui` | `399fc6e0ea65059e37de680f11ebbd177bf7d4ff` | `storytold/egui` (= `craft::egui_fork::REV`) |
| `winit` | `3fd7ae64762f82a73b78bd24f453f82c4291067d` | `ussoewwin/craft-libs` |
