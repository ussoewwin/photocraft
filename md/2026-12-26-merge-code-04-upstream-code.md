# 2026-12-26 Merge Record 04 — Cross-Repo Upstream Code & Pins

## Pinned revisions

| Dependency | Revision |
|---|---|
| `ussoewwin/craft-libs` (`v1.4.0`) | `d9ca93445ff6844c719db43a7ac32793132c30aa` (`48+2` manifest refs, `121` `Cargo.lock` entries) |
| `storytold/egui` (`craft::egui_fork::REV`) | `3825167ffcd80f99c1c72993f084d7cd86c50ba9` |
| `winit` | `60d49bec0ab21a0f085dd0f89587771d42fdeda4` |
| `storytold/craft-i18n` (`craft-i18n.rev`) | `3cce58e1cf01573ef18ab2d80680fa1678045cbb` (includes `gu`, `or`) |

## Upstream evolution adopted

- **`craft-libs` `runtime/windows.rs` & `ui-test-kit/src/windows.rs`**: both files returned to `0` diff against `b4436502e0` (upstream doc comment on `synthesized_releases` restored; upstream `in_opening_order` test harness adopted).
- **`craft-libs` `ui-contract` stack boxing & `opt-level=1`**: `Env::install_boxed` / `restore_boxed`, `body_step_args`, boxed `Cx`/`LabelsFound`, `&mut LabelsFound`, and `opt-level=1` for `craft-ui-contract` dev profile keep 16-level nesting within the 448 KiB Windows stack limit.
- **`craft-libs` `artcraft-ui` unhosted `screen-testing` date helper**: `pub(crate) fn dates(env: &Env)` returns `en-US` only under `#[cfg(feature = "screen-testing")]` when `env.view().host().is_none()` with no `OnceLock` static, satisfying `contract/no-global-state` while preserving `Region::system()` for hosted and production builds.
- **`photocraft` `ui-base` translation migration**: moved fork `i18n/fork/ja/*.tsv` overlay embedding and `JAPANESE_FONT_SAMPLE` from `crates/ui-egui` into `crates/ui-base`, adopting upstream `crates/ui-egui/build.rs` verbatim.
- **`photocraft` `layer_transfer` / `move_tool`**: aligned with non-`Copy` `LayerBox`, 3-argument `drag_to` / `release`, and added non-layered mode refusal (`Duotone`).
- **`photocraft` `system_locale.rs`**: combined upstream `with_system_tags` hook with the fork `ja-JP` `ui.menu.list` check.
- **`craft-cms` check**: `crates/cms/src/profile.rs:559` (`clut.use_trilinear()`) and `crates/cms/tests/fogra39.rs:439` passed without requiring `photocraft` color repairs.
