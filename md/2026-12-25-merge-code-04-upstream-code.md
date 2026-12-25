# 2026-12-25 Merge Record 04 — Upstream Code Alignment & Pins

## Cross-repo pin alignment

- `Cargo.toml`: `48` `ussoewwin/craft-libs` references (including newly added `craft-haptics`) at `rev = "4a1ac23d323c102e9efe81c232b4e8bbc35f3ff9"`.
- `crates/engine-core/Cargo.toml`: `craft-pcraft-tip` at `4a1ac23d323c102e9efe81c232b4e8bbc35f3ff9`.
- `crates/ipp/Cargo.toml`: `craft-ipp` at `4a1ac23d323c102e9efe81c232b4e8bbc35f3ff9`.
- `Cargo.lock`: `119` `ussoewwin/craft-libs` entries at `4a1ac23d323c102e9efe81c232b4e8bbc35f3ff9`.
- `egui`: `3825167ffcd80f99c1c72993f084d7cd86c50ba9` (`= craft::egui_fork::REV`).
- `winit`: `60d49bec0ab21a0f085dd0f89587771d42fdeda4`.
- `craft-i18n`: `e56d26244b`.

## Key upstream convergences adopted

- `photocraft#28278` (Quick Selection cursor badge): adopted upstream's single `quick_selection_badge` in `crates/ui-egui/src/canvas/cursor_policy.rs`, removed fork duplicate, kept `.badge(bar_badge)` on `BrushCursor::new(tip)` with `held` derived from `stroke`, adopted upstream's 3 tests in `quick_selection_cursor_tests.rs`, and aligned fork-only `the_quick_selection_cursor_shows_its_mode_badge` empty-selection assertions.
- `photocraft#28103` (artboard placement beside destination contents): integrated `BoardsBeside` / `center_outside` / `beside` alongside fork `cut` / `cut_id` / `cut_parts` in `crates/engine-core/src/cmd/layer_copy_cmds.rs`, extracting `parse_cut_flag` and `lift_selection_copy` to satisfy `clippy::cognitive_complexity`.
- `craft-libs` `photocraft#27049` (floating document windows above main window): preserved upstream `DocumentWindow::level` `.owned(level == WindowLevel::Palette)`, excluded standing lifted windows from `areas::shapes_above`, omitted modal-blocked non-document tool palettes in `host::viewports_at`, and aligned `Windows::new()` on Windows hosts with upstream `ubuntu-latest` CI.
- `photocraft` `workspace_ui.rs`: retained `workspace_full_reset` always-enabled `Reset` alongside upstream's always-enabled `Delete` confirmation alert.
