# Workspace Full Reset (`workspace_full_reset`): Technical Specification

This document specifies the `workspace_full_reset` fork feature that keeps **Window > Workspace > Reset Workspace** (`workspace.reset`) enabled and restores the full UI environment in line with Photoshop.

- **Key commit:** `05845a4149` (`feat(ui-egui): always enable Reset Workspace and reset full UI environment`, released in `v1.7.4`)
- **Upstream issue:** https://github.com/storytold/photocraft/issues/29811 (referencing `#28309`, `#29238`, and PR `#29495`)
- **Cross-repo boundary:** Implemented entirely in PhotoCraft (`crates/ui-egui`); `craft-libs` (`v1.3.8` `620122c825`) carries `0` diff for this feature.
- **Key file (`v1.7.4` verified line positions at `05845a4149`):**
  - `crates/ui-egui/src/menus/workspace_ui.rs:412-446` (`run`, `WorkspaceCommands::Reset` branch at `L426-443`)
  - `crates/ui-egui/src/menus/workspace_ui.rs:537-545` (`states`, `WorkspaceCommands::Reset` always enabled at `L541`)

---

## 1. Overview & Root Cause

In upstream PhotoCraft, two defects prevented **Window > Workspace > Reset Workspace** from behaving like Photoshop:

1. **Reset command greyed out:** `craft_ui_shell::workspace_states` enables `WorkspaceCommands::Reset` only when `WorkspaceSet::edited` is set or `set.overrides.contains_key(active)`. Because dock edits do not reliably flip those flags before a workspace switch (`select()`), **Reset Workspace** remained disabled right after rearranging, floating, closing, or hiding panels.
2. **Incomplete reset scope:** Calling `run_workspace(..., WorkspaceCommands::Reset)` restored dock geometry and saved workspace extras, leaving transient chrome and bars altered (open flyout, command palette, hidden options bar / status bar / context task bar, repositioned task bar or floating options bar, non-standard screen mode, and Tab/Shift+Tab hidden panels).

---

## 2. Implementation

All changes live in `crates/ui-egui/src/menus/workspace_ui.rs`:

1. **Always-enabled `Reset` state (`states`, `L537-545`):**
   - Calls `workspace_states(&app.workspaces.set)` and overrides `WorkspaceCommands::Reset` to `CommandState::new().enabled(true)` so the menu item and options-bar workspace switcher row remain selectable regardless of `set.edited` / `set.overrides`.
   - Other workspace commands retain the upstream `workspace_states` flags (including modal and perspective-crop gates).
2. **Full UI environment reset (`run`, `L426-443`):**
   - Restores docking and floating panels via `run_workspace` and workspace extras via `restore_extras(app, &current)`.
   - Resets:
     - `app.ui.flyout = None`
     - `app.ui.palette.open = false`
     - `app.ui.panels.options_bar = true`
     - `app.ui.panels.status_bar = true`
     - `app.ui.panels.context_task_bar = true`
     - `app.ui.panels.task_bar = crate::state::TaskBarPlace::default()`
     - `app.ui.task_bar_track = crate::state::TaskBarTrack::default()`
     - `app.ui.view.screen_mode = craft::ui::shell::ScreenMode::Standard`
     - `craft::ui::runtime::frame::request_chrome_toggle(ctx, egui::ViewportId::ROOT, craft::ui::runtime::frame::ChromeToggle::ShowPanels)`
     - `set_options_place(app, OptionsBarPlace::default())?` (docks a floating options bar under the menu bar and clears its remembered floating place)
   - Persists both layouts via `crate::dock::persist(app)` and `crate::dock::persist_task_bar(app)` (followed by `store(app)`).
   - Preserves `menu_bar`, which is controlled by the embedding host.

---

## 3. Merge Policy

- Enforced as fork marker #27 of 27 (`workspace_full_reset`) in `photocraft_sync` MCP `v2.16.1` (with mechanical `fork_marker_registry_sync` README/MCP 1:1 drift guard; checking `crates/ui-egui/src/menus/workspace_ui.rs` for `Fork feature (\`workspace_full_reset\`)`, always-enabled `WorkspaceCommands::Reset`, `ChromeToggle::ShowPanels`, `set_options_place(app, OptionsBarPlace::default())`, `crate::dock::persist_task_bar(app)`, and `md/workspace-full-reset.md`); `photocraft_targeted_tests` includes `test(workspace_ui) or test(workspace_dock)`.
- During `upstream/main` merges, keep both the `WorkspaceCommands::Reset` override in `states()` and the full UI reset block in `run()` in `crates/ui-egui/src/menus/workspace_ui.rs` until upstream resolves `#29811`.
- If upstream changes workspace state or chrome-toggle APIs, adapt the reset calls to the new upstream APIs while preserving full UI reset semantics and persistence.

---

## 4. Measured Verification (`v1.7.4` / `05845a4149`)

- `photocraft_gates`: exit `0` (9 steps: `craftlibs status`, `fmt`, `check --workspace --all-targets`, `clippy -D warnings`, `layers`, `panel-commands`, `wasm`, `parity`, `ci lint`).
- `cargo fmt --check`: exit `0`.
- `cargo clippy -p photocraft-ui-egui --all-targets -- -D warnings`: exit `0`.
- Targeted `photocraft-ui-egui` UI suite (`workspace_ui`, `workspace_dock_tests`, panels): **117 passed, 0 failed** (job `20261224-092929-custom_cargo-acff21`).
- Release build (`photocraft` + `photocraft-cli`) and `photocraft_cleanup` (4/4 match backup, `0` leftovers, `D: free 313.92 GB`):
  - `photocraft.exe` `414,336,000 B` (`34A1C46EBDEA753B`)
  - `photocraft.pdb` `27,668,480 B` (`0242FBC57D25274C`)
  - `photocraft-cli.exe` `167,890,432 B` (`71D88EDDB54CB820`, `photocraft-cli 0.24.6 (dev build, 05845a414)`)
  - `photocraft_cli.pdb` `13,258,752 B` (`C99F12F5F42CC802`)
- `photocraft_sync_mcp`: installed `~/.cargo/bin/photocraft-cli.exe` (`71D88EDDB54CB820`), `20 tools`, `fork_e2e` 5/5 OK.
- Full workspace suite, panic hunt, and corpus measurements remain from the immediately preceding full merge `v1.7.3` (`24eb6281be`, job `20261224-063535-photocraft_all-a38ca5`).
