# 02 — PhotoCraft conflict resolutions & post-merge adaptations (`v1.7.1`)

- **PhotoCraft merge:** `f2cc8be634` merges upstream `main` `9ee205c4b2..358366205d` (`540 files changed, 28479 insertions(+), 3513 deletions(-)`), 3 conflicts, 52 dual-modified kept files; `§3.8` audit dropped_upstream=0 / lost_fork=0; 26 fork markers OK.
- **Conflicts (3):**
  1. `Cargo.lock` — took upstream's lockfile and refreshed it with `photocraft_sync_pins` (`a98c027113`) to all 112 ussoewwin/craft-libs entries at `87000f695df2`.
  2. `crates/ui-egui/src/conditional_mode_change_controls_tests.rs` — took upstream's file whole: helpers made `pub(super)` (`H`, `LEFT`, `RIGHT`, `open_in`, `open_dialog`, `is_open`, `field`, `checked`, `click`, `mode`, `steps`, `ok`, `set`, lines 16 / 19 / 31 / 61), `click` uses kittest's pointer click (`h.get_by_role_and_label(role, label).click(); h.run_steps(3)`), and the trials expect the #13680 RGB Color -> Grayscale opening default.
  3. `crates/ui-egui/src/prefs/prefs_ui/tests.rs` — restored the fork's adapted file (`9ee205c4b2`) for the fork craft-libs API (`ThemeChoice::Mode(craft::theme::ModeChoice::System)`, recursive `theme_rows` through `Node::Submenu`, AppearanceGroup `Mode`, `suite().shown(&scope)`), applied upstream's #25953 label rename (`UI Language`, `UI Font Size`, `UI Scaling`) and the new `workspace_tooltips_tests` module, and read the three Presentation labels below the painted `Presentation` heading (the craft-libs `AppearanceGroup` above also paints a `UI Font Size` row).
- **Post-merge adaptation commits (5):**
  - `a98c027113` — refresh `Cargo.lock` for the craft-libs `87000f695df2` pins (112 entries).
  - `fdab421953` — prefs tests against fork craft-libs: `ThemeChoice::Mode`, `AppearanceGroup` `Mode`, `suite().shown(&scope)`; plus the #25953 labels and `workspace_tooltips_tests` (46+/22-).
  - `9ad6703162` — `presentation_labels_tests.rs` and the interface page order test look below the `Presentation` heading (the AppearanceGroup `UI Font Size` row wins the first-match test otherwise; `[805.5, 593.5, 861.5]`).
  - `49d313c239` — rustfmt of the test helper (`cargo fmt -- --check`).
  - `8aa943225e` — `brush_picker_anchor_tests.rs`: the chip picker anchor test expects the restored content-fit (`378.5 x 863`) height (> 361), not the upstream #25074 fixed 280 x 360.
- **Fork feature this round:** the brush picker chip popup fits its content again — `CHIP_POPUP_SIZE` (280 x 360) and `centered_size(CHIP_POPUP_SIZE)` removed from `crates/ui-egui/src/tools/brush_picker.rs`, restoring the pre-#25074 `Overlay::dropdown().fit` content fit; docs updated to the 26 fork markers (`japanese_kana_sample` + `brush_picker_content_size`).
