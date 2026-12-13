# 01 — craft-libs Sync & Pin Alignment (`v1.3.0` / `3cbe523bb3`)

- **craft-libs merge:** `3cbe523bb3` (`493418563a..048ccbe35b`, `515 files changed, 20869 insertions(+), 2235 deletions(-)`, `0` conflicts, `15` kept dual-modified files).
- **Release tag:** `v1.3.0` (`2f01e656d1` docs/changelog on top of `3cbe523bb3`).
- **Workspace pins updated:**
  - `Cargo.toml`: `46` `ussoewwin/craft-libs` entries -> `3cbe523bb3dcc7461b4e6f5104c64636d7d0c568`; `14` `egui` patches -> `dab3e05b3ee4636814834c5d846e12ebcf133dc6`; `winit` -> `60d49bec0ab21a0f085dd0f89587771d42fdeda4`.
  - `crates/engine-core/Cargo.toml` (`craft-pcraft-tip`) and `crates/ipp/Cargo.toml` (`craft-ipp`) -> `ussoewwin/craft-libs` `3cbe523bb3dcc7461b4e6f5104c64636d7d0c568`.
  - `Cargo.lock`: refreshed via `cargo update -p zip` (`zip` `9.5.1 -> 9.9.0` for `craft-zip ^9.8.2`) and `cargo metadata`.
- **craft-libs verification (`3cbe523bb3`):** `craftlibs_design_lint` `103` passed (`81.15s`), `craftlibs_fork_tests` `6,459` + `162` passed (`808.08s`), `craftlibs_clippy` exit 0 (`354.74s`), `craftlibs_workspace_tests` `29,506` passed (`3040.38s`).
