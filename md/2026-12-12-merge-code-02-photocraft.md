# 02 — photocraft: the upstream merge (`bdb0c0ce46`) and repairs (`2971165f9d`)

## The range

| fact | value |
|---|---|
| fork base | `ab1e007fff` (`v1.6.2` + `md/README.md`) |
| upstream tip merged | `6f2c920b2f` |
| last round's upstream tip | `dd5bf443c1` |
| upstream range | `dd5bf443c1..6f2c920b2f` |
| commits | **777** total, **469** non-merge |
| files | **519** |
| lines | `+30,253 / -1,936` |
| merge commit | `bdb0c0ce46` (`8` conflicts resolved; `42` kept files differing from both parents) |
| repair commit | `2971165f9d` (`4` files, `+22 / -4`) |

## Conflicts and repairs

1. `Cargo.toml`, `Cargo.lock`, `crates/engine-core/Cargo.toml`, `crates/ipp/Cargo.toml`:
   - **Role.** Workspace and crate manifest/lock pins.
   - **What it does.** Aligns all `46+2` manifest references and `107` `Cargo.lock` entries to `ussoewwin/craft-libs` `4647d76758fe96ed4e97ddeba1f3576cfb56a662`, `egui` to `131f0f905fe8836407e92f2d7a3628133e2bcb6e`, and `winit` to `60d49bec0ab21a0f085dd0f89587771d42fdeda4`.
   - **If reverted / How checked.** Pin guard or `cargo metadata` fails. Checked by `photocraft_gates` (exit 0) and `photocraft_build_release` (exit 0).
2. `crates/io/src/lib.rs`:
   - **Role.** PSD/PSB import entry point (`import_psd`).
   - **What it does.** Retains `drop(admission_guard.into_inner());` before `text_import::prepare(&mut document, txt2.as_ref(), ctl).map_err(|_| IoError::Cancelled)?;`.
   - **If reverted / How checked.** Fails compilation without `ctl` or risks PSD admission-gate contention. Checked by `photocraft_workspace_tests` (22,823 passed) and `photocraft_test_corpus` (3,208 passed).
3. `crates/ui-egui/src/dialogs/file_ui/print.rs`:
   - **Role.** Print dialog state initialisation (`open_print`).
   - **What it does.** Keeps fork comment alongside upstream's CMYK `colorHandling` fallback.
   - **If reverted / How checked.** Non-CMYK documents with `"separations"` fail to reset to `"photocraftManages"`. Checked by `photocraft_workspace_tests` (22,823 passed).
4. `crates/engine-paint/src/cmd/pick_cmds.rs`:
   - **Role.** Move-tool Auto-Select hit-testing (`pick_target_with_locked`).
   - **What it does.** Passes `pasteboard = true` (`layers_hit(doc, x, y, true, true)`) to match upstream's 5-argument `layers_hit`.
   - **If reverted / How checked.** Fails compilation (`error[E0061]`). Checked by `photocraft_gates` (exit 0) and `photocraft_workspace_tests` (22,823 passed).
5. `crates/ui-egui/src/panels/layer_transfer.rs`, `crates/ui-egui/src/panels/layer_transfer/tests.rs`, `crates/ui-egui/src/canvas/document_windows.rs`:
   - **Role.** Cross-document layer/selection/mask transfer and floating-window orchestration.
   - **What it does.** Preserves fork `mask`, `viewport`, `armed`, `st_has_selection`, `move_blocked`/`layer_box` cleanup, and `selection`/`cut`/`target` command parameters alongside upstream `prepared_target`, `PointerStatus`, `retire_released_viewports`, and `DropTarget`; sets `viewport: egui::ViewportId::ROOT` in `panel_transfer`; removes redundant `layer_transfer::finish` call in `document_windows::extra_windows`; adds `mask: false, viewport: egui::ViewportId::ROOT` to the six new upstream `Transfer` test literals.
   - **If reverted / How checked.** Reverting `extra_windows` removal triggers 3x duplicate drops in `a_layers_panel_drag_with_floating_windows` (`left: 4, right: 2`); reverting `mask`/`viewport` breaks `#11971` tests and compilation. Checked by `photocraft_targeted_tests` (`layer_transfer` 49/49, total 275 passed) and `photocraft_workspace_tests` (22,823 passed).

## Verification at `2971165f9d`

| stage | result | elapsed |
|---|---|---|
| `photocraft_gates` | exit 0 (fmt, check, clippy, layers, panel-commands, wasm, parity, lint) | 123.79 s |
| `photocraft_targeted_tests` | **4,785 + 275 passed / 0 failed** (12 skipped) | 490.13 s |
| `photocraft_workspace_tests` | **22,823 passed (6 slow) / 102 skipped / 0 failed** | 2,104.09 s |
| `photocraft_panic_hunt` | **8 passed / 0 failed** (1 filtered out) | 28.32 s |
| `photocraft_test_corpus` | **1 + 38 + 1,379 + 1 + 274 + 799 + 716 = 3,208 passed / 0 failed** | 77.0 s |
| `photocraft_build_release` | exit 0, `photocraft-cli 0.24.6 (dev build, 2971165f9)`, 4/4 backup match, smoke `EXITED: 0` | 2,247.31 s |

Product files:
- `photocraft.exe` 344,673,280 B (`C1E5B01E906FF524`)
- `photocraft.pdb` 24,301,568 B (`C145C3345CC3870B`)
- `photocraft-cli.exe` 146,512,384 B (`3D67F65DD0C0C686`)
- `photocraft_cli.pdb` 11,694,080 B (`EAE9C8D4E3D09257`)
