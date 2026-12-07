# `craft-libs` Upstream Sync (`7553bf9a80..bccf5694d9`, Release `v1.2.3`)

## Merge Summary

- Merge commit: `a9619090c014` (parents `7553bf9a80` fork, `bccf5694d9` `upstream/main`)
- Upstream volume: `1,011` commits (`572` non-merge); merge diff `907 files changed, 158786 insertions(+), 3775 deletions(-)`
- `upstream/main` behind count at verified `HEAD` (`8f00aad601`): `0`
- Conflict files (`6`): `CHANGELOG.md`, `crates/font-manager/src/picker.rs`, `crates/font-manager/src/picker/rank.rs`, `crates/font-manager/src/picker/rows.rs`, `crates/ui-contract/src/runtime/windows.rs`, `crates/ui-widgets/src/pickers/select.rs`
- Dual-modified kept files (`21`): `CHANGELOG.md`, `Cargo.lock`, `crates/automation/tests/it/control.rs`, `crates/automation/tests/it/synthetic.rs`, `crates/font-manager/src/picker.rs`, `crates/font-manager/src/picker/rank.rs`, `crates/font-manager/src/picker/rows.rs`, `crates/font-manager/tests/it/picker.rs`, `crates/pages/tests/it/views.rs`, `crates/print/src/lib.rs`, `crates/ui-contract/src/primitives/mod.rs`, `crates/ui-contract/src/runtime/egui/text_edit.rs`, `crates/ui-contract/src/runtime/keys.rs`, `crates/ui-contract/src/runtime/keys/input.rs`, `crates/ui-contract/src/runtime/keys/route.rs`, `crates/ui-contract/src/runtime/layout_memory.rs`, `crates/ui-contract/src/runtime/windows.rs`, `crates/ui-contract/tests/it/runtime/mod.rs`, `crates/ui-contract/tests/it/runtime/windows.rs`, `crates/ui-panels/src/rails/flyout.rs`, `crates/ui-widgets/src/pickers/select.rs`

## Post-Merge Repair Commits

1. `6ffe1cfb8c` — `fix(font-manager): pass RowText into style_sample`
   - Upstream added per-style rows (`style_sample()`) in `crates/font-manager/src/picker/rows.rs` (`lines 609-630, 897-912`).
   - Threaded `RowText { text, auto }` into `style_sample` and its call site in `popup` so style rows compile and respect `auto` Japanese kana sample rules identically to family rows.
2. `8f00aad601` — `fix(ui-contract): adopt upstream windows lost-button handling for touch`
   - Upstream updated `crates/ui-contract/src/runtime/windows.rs` (`lines 434-447`) with `touching` and `injected::held_button(ctx, viewport, *button)`.
   - Adopted upstream's lost-button filter directly and retired the fork's temporary `os_reported: HeldButtons` guard (`a9619090c014^2..8f00aad601` leaves only a 1-line comment delta in `synthesized_releases`), so `a_contact_canceled_under_a_modal_in_another_window_lets_its_press_go`, `a_contact_without_a_delivered_press_does_not_hold_a_mouse_press`, and `a_touch_contacts_press_stays_down_while_the_platform_reports_the_mouse_button_up` pass.

## Verification Results (`8f00aad601`)

| Suite | Result | Duration |
|---|---|---|
| `craftlibs_design_lint` | 29 passed / 0 failed | 56.68s |
| `craftlibs_fork_tests` | 5,246 passed + 132 `craft-pages --features screen-testing --lib` passed / 0 failed | 491.99s |
| `craftlibs_clippy` | exit 0 (`--workspace --all-targets -- -D warnings`) | 288.26s |
| `craftlibs_workspace_tests` | 24,946 passed / 0 failed / 67 skipped | 2,562.85s |

Pushed to `fork/main` (`7553bf9a80..8f00aad601`) before updating `photocraft` pins.
