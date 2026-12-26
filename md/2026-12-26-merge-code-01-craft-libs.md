# 2026-12-26 Merge Record 01 — `craft-libs` (`v1.4.0`)

- Pre-merge fork HEAD: `f0512127c2` (`v1.3.9`)
- Upstream tip merged: `b4436502e0` (`1,226` commits, `769` non-merge over `22f3fe41fb..b4436502e0`)
- Merge commit: `416eaa1bcd8f` (`1023 files changed, 100089 insertions(+), 8255 deletions(-)`)
- Verified code HEAD: `d9ca93445ff6844c719db43a7ac32793132c30aa`
- Release tag: `v1.4.0` (`d829be5d96` -> `cb4caf5c82`)
- `egui_fork::REV`: `3825167ffcd80f99c1c72993f084d7cd86c50ba9`
- `winit`: `60d49bec0ab21a0f085dd0f89587771d42fdeda4`

## Conflicts resolved (6)

1. `crates/ui-contract/src/contract/body/hooks.rs`: kept boxed `Env::install_boxed` / `restore_boxed` and `body_step_args` split alongside upstream container lifecycle hooks.
2. `crates/ui-contract/src/runtime/windows.rs`: adopted upstream updates and restored the doc comment on `synthesized_releases` (`0` diff vs `b4436502e0`).
3. `crates/ui-contract/src/runtime/windows/host.rs`: aligned `viewports_at` with upstream `WindowLevel`, `overlay::modal_elsewhere`, and OS rules (`0` diff vs `b4436502e0`).
4. `crates/ui-contract/src/testing/key_trials.rs`: merged upstream `ActivateKeys` import while keeping fork bare-Space activation trials.
5. `crates/ui-test-kit/src/windows.rs`: adopted upstream `in_opening_order` and OS-explicit harness (`0` diff vs `b4436502e0`).
6. `crates/ui-widgets/src/buttons/icon_button.rs`: retained `KeyUse::of(Input::Pointer).with_space_activation()`.

## Post-merge repairs (12 commits)

- `b0322cdc3b`: aligned `host.rs` with upstream OS rules, fixed unbounded row width, boxed `LabelsFound`, handled `Escape` on preset prompt.
- `a5ca1ef8bc`: boxed `AppValues`/`derive_local` and split recursive frames off stack for the 448 KiB Windows limit.
- `fcb1a5ecea`: boxed `Cx`/`LabelsFound` across `finish`/`body_took` and validated `fits_one_line_narrowed` width on real pass.
- `a9296c33a6`: enabled `opt-level=1` for `craft-ui-contract` dev profile and used `flow_room` in `fits_line`.
- `cbe0ad5ba7`: fell back to `last_measured` width in `fits_one_line_narrowed` on reused passes.
- `18a7c43e6e`: treated `FillWidth` body as `fill_body` only when parent `gives_width()`.
- `30d88b6dc0`: resolved `clippy::boxed_local` in `body_took` and `finish_boxed`.
- `066c03cbf7`: took `reached`/`unsettled` via `&mut LabelsFound` in `body_took`.
- `24bf15c5cf`: restored `fill_body` for dialog stacks and sized `NamedPresetRow` to content.
- `85780310ca`: scoped `gives_width()` shrink check to `content_in_bar` bodies and restored `Region::system()` test dates.
- `bc6d0c0a94`: defaulted unhosted `screen-testing` date formatting in `craft-artcraft-ui` to `en-US`.
- `d9ca93445f`: removed static `OnceLock` in `dates()` to satisfy `contract/no-global-state`.

## Manifest & lockfile alignment

- `photocraft` manifests (`Cargo.toml` `48` refs, `crates/engine-core/Cargo.toml` `1` ref, `crates/ipp/Cargo.toml` `1` ref) and `Cargo.lock` (`121` entries) pin `rev = "d9ca93445ff6844c719db43a7ac32793132c30aa"`.
