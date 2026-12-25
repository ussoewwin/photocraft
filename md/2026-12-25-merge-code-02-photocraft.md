# 2026-12-25 Merge Record 02 — `photocraft` (`v1.7.5`)

- Pre-merge fork HEAD: `237c123b85` (`v1.7.4`)
- Upstream tip merged: `8514f6e448` (`587` commits, `386` non-merge)
- Merge commit: `2a9fc533f6dd` (`366 files changed, 20001 insertions(+), 1565 deletions(-)`)
- Verified HEAD: `669271e9cff04b69fe57da67f47ce7810b5d5f46`
- Menu parity: `712 of 716 menu items live (99.4%)`

## Conflicts resolved (10)

1. `Cargo.lock`: took upstream lockfile and refreshed to `ussoewwin/craft-libs` `4a1ac23d32` (`119` entries) via `photocraft_sync_pins`.
2. `Cargo.toml`: took upstream (retaining new `craft-haptics`) and aligned all `48` root `craft-libs` pins to `4a1ac23d32`.
3. `crates/engine-core/Cargo.toml`: aligned `craft-pcraft-tip` to `4a1ac23d32`.
4. `crates/ipp/Cargo.toml`: aligned `craft-ipp` to `4a1ac23d32`.
5. `crates/engine-core/src/cmd/layer_copy_cmds.rs`: kept fork `cut` / `mask_target` / `CutPartsOf` alongside upstream `picked` / `BoardsBeside` / `center_outside` / `beside` and merged `params` doc text.
6. `crates/ui-egui/src/canvas/cursor_policy.rs`: kept upstream `#28278` single `quick_selection_badge` implementation and removed fork duplicate.
7. `crates/ui-egui/src/canvas/document_windows.rs`: kept `window_vid = Some(ui.ctx().viewport_id());` together with upstream `app.framework.windows.note_document(ui);` and `layer = ui.layer_id();`.
8. `crates/ui-egui/src/canvas/quick_selection_cursor_tests.rs`: adopted upstream's 3 `#28278` tests (`the_sign_follows_the_mode_and_the_keys`, `new_over_the_selection_shows_the_marquees_move_cursor`, `a_drag_shows_what_its_release_does`), keeping `cursors_without_a_ring_keep_their_pointer`.
9. `crates/ui-egui/src/menus/workspace_ui.rs`: kept `ctx: &egui::Context` and upstream doc text; kept both always-enabled `WorkspaceCommands::Reset` (`workspace_full_reset`) and upstream always-enabled `WorkspaceCommands::Delete`.
10. `crates/ui-egui/src/tools/brush_cursor.rs`: kept `held` from upstream `stroke` filter, `bar_badge = (tool == Tool::QuickSelection)`, `.badge(bar_badge)` on `BrushCursor::new(tip)`, and `ring.marked(false, Some(badge))`.

## Post-merge repairs (5 commits)

- `6e7a8443e4`: synced 50 manifest pins and 119 `Cargo.lock` entries to `craft-libs` `4a1ac23d32`.
- `496d627fbd`: restored `use craft::keymap::Mods;` in `brush_cursor.rs`.
- `6887049a81`: extracted `parse_cut_flag` from `copy_to_document` (`layer_copy_cmds.rs`).
- `4c59906f8c`: extracted `lift_selection_copy` from `copy_to_document` (`layer_copy_cmds.rs`) for `clippy::cognitive_complexity`.
- `669271e9cf`: adapted fork-only `the_quick_selection_cursor_shows_its_mode_badge` empty-selection expectations to upstream `#28278` (no assertions removed or ignored).
