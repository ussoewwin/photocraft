# 03 — Upstream range & verification inventory (`v1.7.1`)

- **Upstream ranges:** photocraft `9ee205c4b2..358366205d` = 680 commits (381 non-merge), `540 files changed, 28479 insertions(+), 3513 deletions(-)`; craft-libs `299d1c0bc2..9445575783` = 236 commits (142 non-merge), `314 files changed, 25354 insertions(+), 1182 deletions(-)`.
- **Merge commits:** photocraft `f2cc8be634` (parent `9ee205c4b2` + upstream `358366205d`); craft-libs `4ee84199ce` (parent `299d1c0bc2` + upstream `9445575783`).
- **Frozen upstream tips at verification:** photocraft `358366205d` (tested `8aa943225e`), craft-libs `9445575783` (tested `87000f695d`).
- **Verification ledger:**
  - craftlibs `87000f695df2`: design_lint exit 0 (74.22s; 113 passed), fork_tests exit 0 (535.41s; 7,753 passed / 3 skipped + craft-pages 174 passed), clippy exit 0 (8.75s), workspace_tests exit 0 (2930.84s; 32,939 passed / 83 skipped / 0 failed) — job `20261220-021149-craftlibs_all-572193`.
  - photocraft `8aa943225edc`: gates exit 0 (353.53s; 9 steps), targeted_tests exit 0 (805.11s; 6,483 + 3 + 567 passed), workspace_tests exit 0 (3507.94s; 30,179 passed / 103 skipped / 0 failed), panic_hunt exit 0 (130.61s; 8 passed), test_corpus exit 0 (1918.18s; 3,696 passed / 31 ignored), build_release exit 0 (5136.41s; CLI `0.24.6 (dev build, 8aa943225)`, smoke `WINDOW: PhotoCraft`) — job `20261220-070941-photocraft_all-04bb81`.
- **Pre-repair failures observed (fixed in this round):**
  - `20261220-000133-craftlibs_all-e4be90` — workspace 32,937 passed / 2 failed: `craft-settings integration::items::settings_in_browser_items_survive_a_reload_and_an_oversized_save`, `craft-theme-automation::mcp files_stay_inside_the_roots_and_the_library_needs_its_grant` (upstream Windows tests vs fork production behavior; fixed by `87000f695d`).
  - `20261220-032810-photocraft_all-a1ceef` — targeted stage: `presentation_labels_tests::the_presentation_rows_read_ui_language_ui_font_size_and_ui_scaling` failed on the AppearanceGroup `UI Font Size` row (fixed by `9ad6703162`).
  - `20261220-045908-photocraft_all-812729` — gates Step 2 `cargo fmt -- --check` failed after the test adaptation (fixed by `49d313c239`).
  - `20261220-050054-photocraft_all-e0a49e` — workspace 30,178 passed / 1 failed: `brush_picker_anchor_tests::the_chip_picker_opens_under_the_chip_fitting_its_content` (the height assertion; fixed by `8aa943225e`).
