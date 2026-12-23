# 2026-12-24 — `craft-libs` Merge & Pin Sync (`v1.3.8`)

## Upstream Sync & Conflict Resolution

- **Merge commit:** `f8d37e8ebe58` (upstream `55a005a043..c3fb99ac7c`: `911` commits, `686` non-merge; `962 files changed, 76749 insertions(+), 7309 deletions(-)`).
- **Conflicts resolved (`3`):**
  - `crates/ui-contract/tests/it/body/nesting.rs`: adopted upstream's 448 KiB and 512 KiB nesting stack trials (`sixteen_nested_containers_show_on_a_448_kib_stack`, `sixteen_nested_containers_show_on_a_512_kib_stack`).
  - `crates/ui-panels/src/rails/flyout.rs`: merged upstream's `Input` import with fork `KeyUse::of(Input::Pointer).with_space_activation()` on `FlyoutButton`.
  - `crates/ui-panels/src/sections/footer.rs`: adopted upstream's probe-based `FooterBar` end-group layout measurement (`EndGroup::Probe` / `layout_memory::emit_width`) and `StandardPrompt::preserve_button_order` doc update.
- **Dual-modified kept files:** `25` (`dropped_upstream = 0`, `lost_fork = 0`).
- **Post-merge repair (`620122c825`):** heap-boxed recursive frame state (`Env::install_boxed`, `restore_boxed`, `MemoryStage`, `CxCore`, `Pass`, `Cx`, `BodyRun`, `BodyCx`) with `#[inline(never)]` helpers across `crates/ui-contract/src/runtime/env.rs`, `contract/run.rs`, `contract/run/typed.rs`, `contract/body/hooks.rs`, and `layout/body.rs` so sixteen nested containers pass inside the 448 KiB Windows unoptimized debug stack limit.

## Manifest & Lockfile Sync

- `photocraft` workspace manifests (`Cargo.toml` 47 refs, `crates/engine-core/Cargo.toml` 1 ref, `crates/ipp/Cargo.toml` 1 ref) and `Cargo.lock` (`116` `ussoewwin/craft-libs` package entries) pin `rev = "620122c825caf491407910088f36788f3bcafadf"`.
- `egui_fork::REV` = `3825167ffcd80f99c1c72993f084d7cd86c50ba9`; `winit` = `60d49bec0ab21a0f085dd0f89587771d42fdeda4`.
- Cross-repo `crates/cms/` changes: `profile.rs:559` (`clut.use_trilinear();`), `tests/fogra39.rs:439` (`assert!(worst <= 2.5, ...)`).
- Verified `craft-libs` 4-suite results at `620122c825` (`20261223-203806-craftlibs_all-79557a`):
  - `craftlibs_design_lint`: `115 passed (1 slow), 0 skipped` (`134.70s`)
  - `craftlibs_fork_tests`: `8,388 passed, 3 skipped` + `craft-pages --features screen-testing --lib`: `179 passed, 0 failed` (`1,854.05s`)
  - `craftlibs_clippy`: exit 0 (`401.98s`)
  - `craftlibs_workspace_tests`: `34,384 passed (16 slow), 84 skipped` (`6,219.74s`)
