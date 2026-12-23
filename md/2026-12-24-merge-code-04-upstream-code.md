# 2026-12-24 — Upstream Code Behind Each Resolution (`v1.7.3` / craft-libs `v1.3.8`)

## Pinned `egui` Revision

```rust
// craft-libs/crates/craft/src/egui_fork.rs:6
pub const REV: &str = "3825167ffcd80f99c1c72993f084d7cd86c50ba9";
```

## Key Upstream Triggers (`photocraft` `8035f0c492` / `27daf5bb78`, `craft-libs` `c3fb99ac7c`)

- **Conflict `crates/engine-core/Cargo.toml:22`:** `craft-pcraft-tip = { package = "craft-pcraft-format", git = "https://github.com/storytold/craft-libs", rev = "ecd3e1e8e5110ef6c3e4767d39c589cc3a4bbbea" }`
- **Conflict `crates/ipp/Cargo.toml:10`:** `craft-ipp = { git = "https://github.com/storytold/craft-libs", rev = "ecd3e1e8e5110ef6c3e4767d39c589cc3a4bbbea" }`
- **Conflict `crates/engine-core/src/cmd/layer_copy_cmds.rs:648`:** `return Err(EngineError::Other(format!("layers can't be copied with a {:?} {role} document", doc.mode)));`
- **Conflict `crates/ui-egui/src/canvas/tools/move_tool.rs:375`:** `run.box_rect = moving_box(app, false);`
- **Conflict `crates/ui-egui/src/menus/view_cmds/arrange.rs:300`:** `let arranged = run_arrange(&mut app.ui.document_windows, command, &space);`
- **Conflict `crates/ui-egui/src/panels/tool_commands.rs:69`:** `ColorReplacement,` (fork inserts `LamaCleaner` directly after, without default `"B"`)
- **Post-merge `PR #21295` (`crates/engine-core/src/keymap_defs.rs:253`):**
  ```rust
  assert_eq!(stolen.taken_from.len(), 5, "a non-tool command still takes B from all five tools: {:?}", stolen.taken_from);
  ```
- **Post-merge `shortcut_capture_tests.rs:150` (`8035f0c492`):**
  ```rust
  ("edit.search", "B", &["tools.select.brush", "tools.select.pencil", "tools.select.colorReplacement", "tools.select.mixerBrush"]),
  ```
- **Post-merge async `AgentLink` (`27daf5bb78`):**
  - `crates/ui-egui/src/prefs/prefs_ui/agents_tests.rs:42`: `AgentLink::new(Some(dir.to_path_buf()), "PhotoCraft test").jobs(Arc::new(craft::host::InlineJobs))`
  - `crates/ui-egui/src/agent_panel_tests.rs:29`: `app.services.agent_link = Some(AgentLink::new(Some(dir), "PhotoCraft test").jobs(std::sync::Arc::new(craft::host::InlineJobs)));`
- **Post-merge theme star accessibility (`27daf5bb78`):** `crates/ui-egui/src/prefs/prefs_ui/tests.rs:515` (`query_all_by_label("Add to Favorites")` on hovered row)
- **Post-merge `storytold/craft-libs#10849` (`27daf5bb78`):** `crates/ui-egui/src/canvas/testing.rs:315`:
  ```rust
  host.inject_click(egui::ViewportId::ROOT, pos, PointerButton::Primary, 1, held(mods), false);
  ```
- **Cross-repo `craft-libs` CMS changes (`55a005a043..c3fb99ac7c`):**
  - `craft-libs/crates/cms/src/profile.rs:559: clut.use_trilinear();`
  - `craft-libs/crates/cms/tests/fogra39.rs:439: assert!(worst <= 2.5, "worst ink difference {worst} %");`
- **Cross-repo `craft-libs` 448 KiB nesting stack fix (`c3fb99ac7c`):**
  - `crates/ui-contract/tests/it/body/nesting.rs:14`: `#[trial]` (`sixteen_nested_containers_show_on_a_448_kib_stack`)
  - `crates/ui-contract/src/contract/body/hooks.rs:1546`: `let installed = Env::install_for(&measure_ui, at.env.clone());`
  - `crates/ui-contract/src/contract/run.rs:1867`: `fn open_stage(&self, t: &dyn Erased) -> MemoryStage {`
  - `crates/ui-contract/src/contract/run/typed.rs:222`: `let mut cx = self.cx(core, style);`
  - `crates/ui-contract/src/layout/body.rs:3334`: `let installed = Env::install_for(ui, env.clone());`
  - `crates/ui-contract/src/runtime/env.rs:1308`: `Installed { viewport, node, previous }`
