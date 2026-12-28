# Workspace Full Reset (`workspace_full_reset`): Technical Specification

This document specifies the `workspace_full_reset` fork feature that keeps **Window > Workspace > Reset Workspace** (`workspace.reset`) enabled and restores the full UI environment in line with Photoshop.

- **Key commit:** `05845a4149` (`feat(ui-egui): always enable Reset Workspace and reset full UI environment`, released in `v1.7.4`; carried in `v1.7.7` `0fd398f87f`)
- **Upstream issue:** https://github.com/storytold/photocraft/issues/29811 (referencing `#28309`, `#29238`, and PR `#29495`)
- **Cross-repo boundary:** Implemented entirely in PhotoCraft (`crates/ui-egui`); `craft-libs` (`v1.4.1` `12413c88fc`) carries `0` diff for this feature.
- **Key file (`v1.7.7` verified line positions at `0fd398f87f`):**
  - `crates/ui-egui/src/menus/workspace_ui.rs:794-815` (`run`, `WorkspaceCommands::Reset` branch at `L794`, `ChromeToggle::ShowPanels` at `L810`)
  - `crates/ui-egui/src/menus/workspace_ui.rs:969-970` (`states`, `WorkspaceCommands::Reset` always enabled at `L969` alongside upstream `Delete` at `L970`)

---

## 1. Overview & Root Cause

In upstream PhotoCraft, two defects prevented **Window > Workspace > Reset Workspace** from behaving like Photoshop:

1. **Reset command greyed out:** `craft_ui_shell::workspace_states` enables `WorkspaceCommands::Reset` only when `WorkspaceSet::edited` is set or `set.overrides.contains_key(active)`. Because dock edits do not reliably flip those flags before a workspace switch (`select()`), **Reset Workspace** remained disabled right after rearranging, floating, closing, or hiding panels.
2. **Incomplete reset scope:** Calling `run_workspace(..., WorkspaceCommands::Reset)` restored dock geometry and saved workspace extras, leaving transient chrome and bars altered (open flyout, command palette, hidden options bar / status bar / context task bar, repositioned task bar or floating options bar, non-standard screen mode, and Tab/Shift+Tab hidden panels).

---

## 2. Implementation

All changes live in `crates/ui-egui/src/menus/workspace_ui.rs`:

1. **Always-enabled `Reset` state (`states`, `L969-970`):**
   - Calls `workspace_states(&app.workspaces.set)` and overrides `WorkspaceCommands::Reset` to `CommandState::new().enabled(true)` (`L969`) so the menu item and options-bar workspace switcher row remain selectable regardless of `set.edited` / `set.overrides`.
   - Other workspace commands retain the upstream `workspace_states` flags (including modal and perspective-crop gates, and upstream's always-enabled `WorkspaceCommands::Delete` at `L970`).
2. **Full UI environment reset (`run`, `L794-815`):**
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

- Enforced as fork marker #27 of 27 (`workspace_full_reset`) in `photocraft_sync` MCP `v2.26.2` (with mechanical `fork_marker_registry_sync` README/MCP 1:1 drift guard; checking `crates/ui-egui/src/menus/workspace_ui.rs` for `Fork feature (\`workspace_full_reset\`)`, always-enabled `WorkspaceCommands::Reset`, `ChromeToggle::ShowPanels`, `set_options_place(app, OptionsBarPlace::default())`, `crate::dock::persist_task_bar(app)`, and `md/workspace-full-reset.md`); `photocraft_targeted_tests` includes `test(workspace_ui) or test(workspace_dock)`.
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

### `v1.7.7` Full-Suite Verification (`0fd398f87f`, `2026-12-28`)

- Carried intact across merge `4794b5d6ad` (`upstream/main` `a1423ee5cd`) with `craft-libs v1.4.1` (`12413c88fc`, `0` diff for this feature).
- `photocraft_gates`: exit `0` (`1,198.12s`, 9 steps).
- `photocraft_targeted_tests`: exit `0` (`1,062.44s`; `8,511 (1 slow, 12 skipped) + 3 (4,215 skipped) + 723 (15,411 skipped)`).
- `photocraft_workspace_tests`: exit `0` (`3,574.85s`; `37,314 passed (1 slow), 102 skipped, 0 failed`).
- `photocraft_panic_hunt`: exit `0` (`166.70s`; `8 passed`).
- `photocraft_test_corpus`: exit `0` (`2,054.83s`; `4,187 passed, 31 ignored`).
- `photocraft_build_release`: exit `0` (`2,425.69s`; `photocraft.exe` `397,663,744 B` `4E4DD0AAAB88501E`, `photocraft.pdb` `44,183,552 B` `4ED53334B741FD6D`, `photocraft-cli.exe` `178,107,392 B` `51FCB567F06F165E`, `photocraft_cli.pdb` `13,783,040 B` `DECB3F1D9D646F3B`), `photocraft_cleanup` 4/4 match backup (`0` leftovers, `D: free 293.66 GB`), `photocraft_sync_mcp` (`v2.26.2`) `tools=20`, `fork_e2e` 5/5 OK, `C:\Program Files\PhotoCraft` deploy OK.

### `v1.7.6` Full-Suite Verification (`f66bbdc85a`, `2026-12-26`)

- Carried intact across merge `af2e68bfda` (`upstream/main` `3f0f2be1e4`) with `craft-libs v1.4.0` (`d9ca93445f`, `0` diff for this feature).
- `photocraft_gates`: exit `0` (`168.61s`, 9 steps).
- `photocraft_targeted_tests`: exit `0` (`470.96s`; `7,699 (1 slow, 12 skipped) + 3 (3,915 skipped) + 788 (14,879 skipped)`).
- `photocraft_workspace_tests`: exit `0` (`3,722.70s`; `35,571 passed (1 slow, 2 flaky), 102 skipped`).
- `photocraft_panic_hunt`: exit `0` (`195.11s`; `8 passed`).
- `photocraft_test_corpus`: exit `0` (`2,123.63s`; `4,076 passed, 31 ignored`).
- `photocraft_build_release`: exit `0` (`29.94s` inc / `3,097.93s` clean; `photocraft.exe` `436,152,832 B` `7208E2E5CE554A67`, `photocraft.pdb` `28,831,744 B` `84ACB62C1580515A`, `photocraft-cli.exe` `173,972,992 B` `31E6D32DB1A553D2`, `photocraft_cli.pdb` `13,627,392 B` `B747D3B73B66265A`), `photocraft_cleanup` 4/4 match backup (`0` leftovers, `D: free 300.38 GB`), `photocraft_sync_mcp` (`v2.22.1`) `tools=20`, `fork_e2e` 5/5 OK.

### `v1.7.5` Full-Suite Verification (`669271e9cf`, `2026-12-25`)

- Carried intact across merge `2a9fc533f6` (`upstream/main` `8514f6e448`) with `craft-libs v1.3.9` (`4a1ac23d32`, `0` diff for this feature).
- `photocraft_gates`: exit `0` (`422.92s`, 9 steps).
- `photocraft_targeted_tests`: exit `0` (`490.23s`; `6,959 (1 slow, 12 skipped) + 3 + 679`).
- `photocraft_workspace_tests`: exit `0` (`3,933.03s`; `32,238 passed (1 slow, 1 flaky), 102 skipped`).
- `photocraft_panic_hunt`: exit `0` (`216.36s`; `8 passed`).
- `photocraft_test_corpus`: exit `0` (`1,042.36s`; `3,838 passed, 31 ignored`).
- `photocraft_build_release`: exit `0` (`2,470.63s`; `photocraft.exe` `419,122,688 B` `F52C3DFD4254ACED`, `photocraft.pdb` `27,938,816 B` `FFD0211AEF7BC6B3`, `photocraft-cli.exe` `169,526,272 B` `0BAF9CA773798395`, `photocraft_cli.pdb` `13,381,632 B` `13AB6217A0BC3432`), `photocraft_cleanup` 4/4 match backup (`0` leftovers, `D: free 272.36 GB`), `photocraft_sync_mcp` (`v2.17.0`) `tools=20`, `fork_e2e` 5/5 OK.
