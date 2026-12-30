# 2026-12-30 Merge Record 01 — `craft-libs` (`v1.4.2`)

- Upstream tip merged: `baecf376e7` (`1750` commits, `934` non-merge over `3355070129..baecf376e7`)
- Merge commit: `6c2f8be28ef6` (`1616 files changed, 197515 insertions(+), 16163 deletions(-)`)
- Verified HEAD: `d07d6f853077f233f19be800e19da01a7d4374ac`
- `egui_fork::REV`: `3825167ffcd80f99c1c72993f084d7cd86c50ba9`
- `winit`: `3825167ffcd80f99c1c72993f084d7cd86c50ba9`

## Conflicts resolved (4)

1. `crates/font-manager/src/picker/rank.rs`
2. `crates/ui-contract/src/primitives/mod.rs`
3. `crates/ui-contract/src/runtime/keys/input.rs`
4. `crates/ui-contract/src/runtime/windows/lift.rs`

## Post-merge commits (4)

- `463c69b8bf refactor(ui-contract): adopt upstream primitives::color_ranges and drop duplicate runtime::egui::text_ink`
- `eaf0266016 refactor(ui-contract): re-export color_ranges from primitives and drop text_ink module`
- `e31ad31246 fix(ui-contract): pass egui_layer through LiftWindow for lifted layer registry`
- `d07d6f8530 fix(mesh-ops): use is_multiple_of(2) for clippy manual_is_multiple_of`
