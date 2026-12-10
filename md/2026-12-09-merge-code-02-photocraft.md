# PhotoCraft: fork code kept in the 2026-12-09 merge

Merges: `35409e3102` (1,227 upstream commits; parents `52b01cffbb` + `da0bdc938d`) and
`7ca5180788` (14 upstream commits; parents `35409e3102` + `8aabe217ae`).
Repair: `8f357d710d`.

Sixteen files conflicted in the first merge; `crates/ui-egui/src/tools/brush_cursor.rs` conflicted
again in the follow-up. Each entry states **Role**, **Hunk**, **If reverted** and **How checked**
(§11.2).

## Cargo.toml (root)

- **Role.** Declares every workspace dependency and pins craft-libs, egui and winit.
- **Hunk.** Upstream's file taken whole (`checkout --theirs`), then the pins rewritten mechanically:
  44 `ussoewwin/craft-libs` references to `933fb49765`, 14 egui `[patch.crates-io]` entries to
  `c4550042e0`, 1 winit entry to `3fd7ae6476`.
- **If reverted.** The pins would point at upstream's `storytold/craft-libs@bf148459cf` and the
  build would use a craft-libs without the fork's widgets; `cargo xtask craftlibs status` fails.
- **How checked.** `cargo xtask craftlibs status`, `cargo xtask layers`, `cargo check --workspace`.

## Cargo.lock

- **Role.** Resolves the exact source of every crate.
- **Hunk.** Upstream's lock taken, then refreshed by `cargo metadata` after the pins moved.
- **If reverted.** The lock would name `storytold/craft-libs` and a stale rev; `cargo build --locked`
  fails.
- **How checked.** `cargo metadata`, then the full `cargo check --workspace --all-targets`.

## crates/engine-core/Cargo.toml, crates/ipp/Cargo.toml

- **Role.** Crate manifests; upstream added `craft-pcraft-tip` (the `.pcraft` tip format) and
  `craft-ipp` (the CUPS client moved into craft-libs).
- **Hunk.** Upstream's new dependency lines kept, with the source rewritten to
  `ussoewwin/craft-libs@933fb49765`.
- **If reverted.** `engine-core` and `ipp` would not resolve those crates, or would resolve them
  from upstream's craft-libs without the fork's revision.
- **How checked.** `cargo check -p photocraft-engine-core -p photocraft-ipp`, then the workspace
  check.

## crates/engine-core/src/cmd/edit_cmds.rs

- **Role.** Clipboard copy/cut commands; `lift` builds a straight-alpha clip tile by tile.
- **Hunk.** Upstream's `lift` + `lift_checked` (cancellable) taken; the fork's `pub(crate)` kept on
  `lift` because `cmd/layer_copy_cmds.rs` calls it across modules.
- **If reverted.** `layer_copy_cmds.rs` fails to compile (`lift` private), or the cancelled Copy
  job converts the rest of a large canvas.
- **How checked.** `cargo check -p photocraft-engine-core`, then the engine-core suite.

## crates/ui-egui/src/app.rs, crates/ui-egui/src/lib.rs

- **Role.** The application state struct and its initialisation.
- **Hunk.** Both sides kept: the fork's `move_blocked*` fields and viewport ids (the refused Move
  press guard) beside upstream's `move_drop` (the Move drag's release redraw). `clear_move_blocked`
  stays in `app.rs`.
- **If reverted.** The fork's Move guard disappears (a refused press could become a cross-document
  transfer), or upstream's Move drop redraw breaks.
- **How checked.** `check_photocraft_fork_markers` (`clear_move_blocked` in `app.rs`), the
  `move_mods` tests, and the workspace suite.

## crates/ui-egui/src/app/framework.rs

- **Role.** Builds the command states the menus read.
- **Hunk.** Upstream's `tool_states` taken: it always sets the translated title (for English the
  translation is the label itself), replacing the fork's conditional version.
- **If reverted.** Two functions with the same purpose would coexist and the fork's version would
  not carry upstream's language-code key.
- **How checked.** `cargo check -p photocraft-ui-egui`, the menu/parity tests.

## crates/ui-egui/src/tools/brush_cursor.rs

- **Role.** The painted brush cursor.
- **Hunk.** Upstream's tip-cell feedback block kept (`app.tip_cell`, `brush_feedback::show_tip_cell`)
  with the fork's `.badge(bar_badge)` on the same builder chain, and upstream's `.tone(tone)`.
- **If reverted.** Quick Selection loses its `+`/`−` badge on the ring, or the Pencil's hidden
  pointer loses its tip outline.
- **How checked.** `cargo check -p photocraft-ui-egui`, the brush-cursor and quick-selection tests.

## crates/ui-egui/src/dialogs/filter_dialog.rs

- **Role.** Parameter rows for filter and adjustment dialogs.
- **Hunk.** Upstream's `__shapePreview` row with `.beside_next()` taken; the fork's `.beside()`
  workaround on the name row removed because upstream's layout now expresses the pairing itself.
- **If reverted.** The Define Custom Shape dialog would place the preview and the name in the wrong
  cells (upstream's row pairing tests fail).
- **How checked.** The filter-dialog tests, then the workspace suite.

## crates/ui-egui/src/tools/type_tool/host.rs

- **Role.** The text caret's line and affinity.
- **Hunk.** Upstream's `caret_with_shift(byte, shift())` taken for the soft-wrap case; the fork's
  hand-written affinity scan removed.
- **If reverted.** The caret at a soft wrap would be drawn on the wrong line when the text is
  shifted.
- **How checked.** `cargo check -p photocraft-ui-egui`, the type-tool tests.

## Test files taken from upstream

`crates/ui-egui/src/canvas/tools/momentary_zoom_scrubby_tests.rs`,
`crates/ui-egui/src/control_ui_pointer_zoom_tests.rs`,
`crates/ui-egui/src/info_tool_hint_tests.rs`,
`crates/ui-egui/src/polygon_lasso_close_cursor_tests.rs`,
`crates/ui-egui/src/tools/move_mods/tests.rs`.

- **Role.** Upstream's own trials for zoom thresholds, the Info panel hint layout, the polygon
  lasso's Ctrl cursor and the nudge ladder.
- **Hunk.** Upstream's version taken whole: the fork had adapted the same expectations for
  craft-libs v1.2.5, and upstream's newer numbers supersede them.
- **If reverted.** The fork's stale expectations would fail against the new craft-libs behaviour.
- **How checked.** The workspace suite (21,701 passed).

## Repair commit `8f357d710d`

Three test expectations adapted to craft-libs `af1bdbc222` ("Layers panel: fitted thumbnails, Small
by default") and the changed edge-reveal body rect.

1. `crates/ui-egui/src/panels/layer_menu_ui/tests.rs` — **Role:** the row menu's checked state.
   **Hunk:** the default thumbnail size expectation `Medium` → `Small`. **If reverted:** the menu
   test fails because the app now defaults to Small. **How checked:** the same test, then the
   workspace suite.
2. `crates/ui-egui/src/panels/layers_panel_ui.rs` — **Role:** `panel_options_missing_fields_deserialize_with_defaults`.
   **Hunk:** the missing-field default `Medium` → `Small`. **If reverted:** the restore test fails.
   **How checked:** the same test.
3. `crates/ui-egui/src/panels/dock_shift_tab_left_column_tests.rs` — **Role:** the Shift+Tab
   left-column test. **Hunk:** the `+10.0` edge-strip offset removed; both states now report the
   same canvas rect. **If reverted:** the test asserts a 10 px shift the shell no longer makes.
   **How checked:** the same test, then the workspace suite.

All three were measured failing before the repair and passing after it; no test was deleted,
weakened, or ignored.
