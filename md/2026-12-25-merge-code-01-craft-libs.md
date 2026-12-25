# 2026-12-25 Merge Record 01 — `craft-libs` (`v1.3.9`)

- Pre-merge fork HEAD: `5f3ebfa92b` (`v1.3.8`)
- Upstream tip merged: `22f3fe41fb` (`494` commits, `305` non-merge)
- Merge commit: `cbf55b9b329f` (`488 files changed, 77509 insertions(+), 3168 deletions(-)`)
- Verified HEAD: `4a1ac23d323c102e9efe81c232b4e8bbc35f3ff9`
- `egui_fork::REV`: `3825167ffcd80f99c1c72993f084d7cd86c50ba9`
- `winit`: `60d49bec0ab21a0f085dd0f89587771d42fdeda4`

## Conflicts resolved (1)

- `crates/font-manager/src/picker/rows.rs`: kept upstream `active` field and fork `sample_choice_auto` call.

## Post-merge repairs (5 commits)

- `383764f362`: `areas::shapes_above` excludes standing lifted windows (`excluding: &[LayerId]`, plus their `transformed_descendants`) via `Lifts::layers` in `lift.rs`; `host::viewports_at` omits modal-blocked non-document tool palettes.
- `1a016d4fe7`: imported `super::WindowLevel` instead of `egui::WindowLevel` in `host.rs`.
- `323e5e619a`: released `PerViewport<Record>` borrow before calling `overlay::modal_elsewhere` in `host::viewports_at`.
- `403032a594`: let compiler infer tuple return in `keep_paint_above_modals` for `clippy::type_complexity`.
- `4a1ac23d32`: aligned `Windows::new()` (`crates/ui-test-kit/src/windows.rs`) under `#[cfg(target_os = "windows")]` with upstream `ubuntu-latest` CI (`Os::Linux` / `Caps::native(Os::Linux)`), keeping explicit `Windows::with(Os::Windows)` tests on Windows.

## Manifest & lockfile alignment

- `photocraft` manifests (`Cargo.toml` 48 refs including new `craft-haptics`, `crates/engine-core/Cargo.toml` 1 ref, `crates/ipp/Cargo.toml` 1 ref) and `Cargo.lock` (`119` entries) pin `rev = "4a1ac23d323c102e9efe81c232b4e8bbc35f3ff9"`.
