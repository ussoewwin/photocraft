# 01 — craft-libs Sync & Pin Alignment (`v1.3.3` / `b095a51cf3`)

- **craft-libs merge:** `6ff21e50c1` (`afab6167eb..ba31c631cc`, `412 files changed, 22,864 insertions(+), 2,197 deletions(-)`, `489` commits, `300` non-merge, `0` conflicts, `15` kept dual-modified files; post-merge trial alignment `b095a51cf3` in `crates/ui-widgets/tests/it/text/selectable.rs`).
- **Release tag:** `v1.3.3` (`92411bc39d`, docs/changelog on top of `b095a51cf3`, pushed to `fork`).
- **Workspace pins updated (`fcac9d55e1`):**
  - `Cargo.toml`: `47` `ussoewwin/craft-libs` entries -> `b095a51cf3d53ca53e1b82df53779aa5b6e87538`; `14` `egui` patches -> `2bb73d8a200c75634e547460124e6ed1b280547f`; `winit` -> `60d49bec0ab21a0f085dd0f89587771d42fdeda4`.
  - `crates/engine-core/Cargo.toml` (`craft-pcraft-tip`) and `crates/ipp/Cargo.toml` (`craft-ipp`) -> `ussoewwin/craft-libs` `b095a51cf3d53ca53e1b82df53779aa5b6e87538`.
  - `Cargo.lock`: refreshed via `cargo metadata` (`111` `ussoewwin/craft-libs` package entries at `b095a51cf3`).
- **craft-libs verification (`b095a51cf3`):** `craftlibs_design_lint` `103` passed (1 slow, 0 skipped) (`80.61s`), `craftlibs_fork_tests` `6,884` (3 skipped) + `162` `craft-pages` passed (`1,247.98s`), `craftlibs_clippy` exit 0 (`119.01s`), `craftlibs_workspace_tests` `30,249` passed (9 slow, 80 skipped, 0 failed) (`2,050.37s`).
