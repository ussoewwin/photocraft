# 2026-12-03 v1.5.5 Round: Conflict Resolution & Code Notes

## 1. `crates/ui-egui/src/canvas/tools/move_tool.rs` (`df069eab65`)

- **Conflict context:** Fork commit history added `clear_move_blocked()`, `record_refused_press`, `locked_hit_at`, `may_transfer`, and `grabbed_layer` cross-document transfer handling (`#11971`) in `MoveRun::press`, `drag`, and `release`. Upstream `be52fb47c` ("fix(ui): lend Rotate View command drags to Move") concurrently added `self.drag_only` / `self.state.pending_drag` at the top of `MoveRun::press` (`U:331-334`).
- **Resolution (`df069eab65`):** Retained `self.scope.with_app(|app| app.clear_move_blocked());` unconditionally at press entry (`lines 387-389` in merged file) BEFORE `if self.drag_only { self.state.pending_drag = Some(([at.x, at.y], pointer.mods)); return ToolAction::Claimed; }`, so any new press (including Rotate View command-drag handoff) clears stale cross-window blocked state cleanly without breaking `drag_only` delegation or double-click view reset.

## 2. `docs/parity-checklist.md` and `docs/scorecard.md` (`df069eab65`)

- **Conflict context:** Fork and upstream both tracked generated metrics tables at the top of `docs/parity-checklist.md` and `docs/scorecard.md`.
- **Resolution & verification:** Accepted upstream's newly added `View | Show | Artboard Names` parity row (`a208e03c7`), bringing `docs/parity-checklist.md` to `666 of 666 menu items live (100.0%)` (`View: 78/78`, `Headless: 518 yes, 48 no (window 48, os 0, engine-gap 0), 0 partial, 100 unknown`) and `docs/scorecard.md` to `settings that do nothing: 9 of 208`. Verified by regenerating via `cargo xtask parity` and `cargo xtask scorecard` in `photocraft_gates` (zero content diff; LF-only CRLF normalized back cleanly).

## 3. `Cargo.toml` and `Cargo.lock` (`1f440e36b2`)

- **Pin update:** Moved all 42 `ussoewwin/craft-libs` crate references in `[workspace.dependencies]` and `[patch.crates-io]` (`Cargo.toml`) and matching `git+https://github.com/ussoewwin/craft-libs?rev=...` package source entries (`Cargo.lock`) from `466d69537f3bdbeee325369e44df3d5c3b034bb6` to `e35a15692685a07e98fb36c891ca650e19f847a4`.
- **`egui` / `winit` alignment:** Preserved `egui_fork::REV = "861d60a65c50850e995bbb3dcee7c1f3b06815f6"` and `winit` `0dfcec0eb62fda5904137a63a6dd0c3d83295f45`, passing `cargo xtask ci` pin parity check.

## 4. `crates/ui-egui/src/prefs/reset_warning_dialogs_tests.rs` (`39d6327746`)

- **Trigger:** Upstream PR #18919 (`148ab641a`) added `confirmation_resets_only_known_warnings_and_persists_even_if_preferences_is_cancelled`, asserting `"Automatically Check for Updates"` via AccessKit. On Japanese Windows hosts (`interface.language = auto`), the UI renders `"アップデートを自動的に確認"`.
- **Resolution (`lines 37-38`):** Added `let _ = app.run("prefs.set", json!({"values": {"interface.language": "en"}}));` inside `harness` after `PhotocraftApp::with_context(...)`, matching the pattern established in `crates/ui-egui/src/prefs/prefs_ui/tests.rs:174`. Verified with `144 passed, 5699 skipped` (`42.488s`) and full `18,027`-test workspace suite.

## 5. `craft-libs`: `crates/ui-panels/src/dialog/trials.rs` & `design/exceptions/craft-ui-panels/dialog.toml` (`e35a156926`)

- **Trigger:** Upstream PR `photocraft#18850` added `a_sized_dialog_shown_after_the_apps_panels_keeps_its_side_buttons_in_a_column` at `trials.rs:1201`.
- **Resolution:** Replaced the inline `Vec2::new(700.0, 400.0)` with `const SIZED_DIALOG_ROOM: Vec2 = Vec2::new(700.0, 400.0);` and documented the intentional full-flow allocation with `// design: allow[contract/allocate]` + `[exception]` count `1` in `design/exceptions/craft-ui-panels/dialog.toml`.
