# 2026-12-22 — `craft-libs` Merge & Pin Sync (`v1.3.7`)

## Upstream Sync & Feature Addition

- **Merge commit:** `08ccd985da821cfdcc1f907274af4b3a14273364` (upstream `51f9512fe1..fc55f798b2`: `418` commits, `297` non-merge; `367 files changed, 27661 insertions(+), 1595 deletions(-)`).
- **Conflicts:** `0` (`6` dual-modified kept files: `CHANGELOG.md`, `Cargo.lock`, `crates/color-ui/src/ui/picker/channel.rs`, `crates/print/src/lib.rs`, `crates/ui-contract/src/primitives/mod.rs`, `crates/ui-contract/src/runtime/layout_memory.rs`; `dropped_upstream = 0`, `lost_fork = 0`).
- **Post-merge code commit (`2488e26438c9433940fc52546c9b0c4827d2ec7f`):**
  - `crates/ui-contract/src/contract/body/placement.rs`: adds `pub fn has_saved_placement_size(ctx: &Context, key: &SaveKey) -> bool`.
  - `crates/ui-contract/src/contract/body.rs` and `crates/ui-contract/src/contract/mod.rs`: re-export `has_saved_placement_size`.
  - `crates/ui-patterns/src/patterns/presets/picker.rs`: adds `#[prop(quantity = "points")] start_size: Option<Vec2>` to `PresetPicker` (`None` by default, copied in `reborrowed`), placing anchored popovers with `Align::Start` before any user resize (`!has_saved_placement_size`) and `Align::Center` on subsequent openings after resize, with `.opening_size(size)` and `.resize_from_start(resizable.is_some())`.
  - `crates/draw/src/ui/brush_presets/picker.rs`: adds `#[prop(quantity = "points")] start_size: Option<Vec2>` on `BrushPresetPicker` and forwards it to `PresetPicker`.

## Manifest & Lockfile Sync

- `photocraft` workspace manifests (`Cargo.toml` 47 refs, `crates/engine-core/Cargo.toml` 1 ref, `crates/ipp/Cargo.toml` 1 ref) and `Cargo.lock` (`115` `ussoewwin/craft-libs` package entries) pin `rev = "2488e26438c9433940fc52546c9b0c4827d2ec7f"`.
- `egui_fork::REV` stays `600b52a40c0198f45567e3768eb359182aae7675` (`14` `[patch.crates-io]` entries); `winit` stays `60d49bec0ab21a0f085dd0f89587771d42fdeda4`.
- Verified `craft-libs` 4-suite results at `2488e26438`:
  - `craftlibs_design_lint`: `114 passed, 0 skipped` (`61.08s`)
  - `craftlibs_fork_tests`: `7,936 passed, 3 skipped` + `craft-pages --features screen-testing --lib`: `178 passed, 0 failed` (`910.77s`)
  - `craftlibs_clippy`: exit 0 (`168.59s`)
  - `craftlibs_workspace_tests`: `33,373 passed (11 slow), 84 skipped` (`3013.12s`)
